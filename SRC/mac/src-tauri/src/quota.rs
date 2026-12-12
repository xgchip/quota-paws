use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
    process::Stdio,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    process::{ChildStdin, ChildStdout, Command},
    time::timeout,
};

#[derive(Debug, Serialize)]
pub struct Window {
    minutes: Option<u64>,
    left: u8,
    reset: Option<i64>,
}

#[derive(Debug, Serialize, PartialEq)]
struct Cards {
    count: u64,
    // 只传可用卡的已知到期时间，不向前端传卡 ID。
    expiries: Vec<i64>,
}

fn reset_cards(limits: &Value) -> Option<Cards> {
    let data = &limits["rateLimitResetCredits"];
    // 服务可能仅返回张数或截断明细，不用数组长度推算可用量。
    let count = data["availableCount"].as_u64()?;
    let mut expiries: Vec<_> = data["credits"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|card| card["status"] == "available")
        .filter_map(|card| card["expiresAt"].as_i64().filter(|&t| t > 0))
        .collect();
    expiries.sort_unstable();
    expiries.truncate(count as usize);
    Some(Cards { count, expiries })
}

#[derive(Default, Serialize)]
pub struct Profile {
    name: String,
    plan: String,
    #[serde(skip)]
    identity: Option<String>,
    windows: Vec<Window>,
    cards: Option<Cards>,
    checked: u64,
    error: Option<&'static str>,
}

type Result<T> = std::result::Result<T, &'static str>;

fn discover(root: &Path, custom: Option<PathBuf>) -> Vec<(String, PathBuf)> {
    let mut candidates = vec![root.join(".codex")];
    if let Ok(entries) = fs::read_dir(root) {
        let mut others: Vec<_> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name();
                let suffix = name.to_str()?.strip_prefix(".codex-")?;
                if suffix.is_empty()
                    || !suffix
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
                {
                    return None;
                }
                let dir = entry.path();
                // 不读取凭证内容，只识别有登录文件或配置文件的目录。
                (dir.join("auth.json").is_file() || dir.join("config.toml").is_file())
                    .then_some(dir)
            })
            .collect();
        others.sort();
        candidates.extend(others);
    }
    candidates.extend(custom);
    let mut seen = HashSet::new();
    candidates
        .into_iter()
        .filter_map(|path| {
            let canonical = fs::canonicalize(&path).ok()?;
            if !canonical.is_dir() || !seen.insert(canonical.clone()) {
                return None;
            }
            let name = path.file_name()?.to_str()?.to_owned();
            Some((name, canonical))
        })
        .collect()
}

fn cli(root: &Path) -> Option<PathBuf> {
    let paths = [
        "/Applications/ChatGPT.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS/codex",
        "/Applications/Codex.app/Contents/Resources/codex",
        "/opt/homebrew/bin/codex",
        "/usr/local/bin/codex",
    ];
    paths
        .into_iter()
        .map(PathBuf::from)
        .chain([
            root.join(".local/bin/codex"),
            root.join(".npm-global/bin/codex"),
        ])
        .chain(
            env::split_paths(&env::var_os("PATH").unwrap_or_default())
                .filter(|p| p.is_absolute())
                .map(|dir| dir.join("codex")),
        )
        .find(|p| p.is_file())
}

fn parse(limits: &Value) -> Result<Vec<Window>> {
    let bucket = limits
        .get("rateLimitsByLimitId")
        .and_then(Value::as_object)
        .filter(|map| !map.is_empty())
        .and_then(|map| map.get("codex"))
        .or_else(|| {
            limits
                .get("rateLimits")
                .filter(|b| b["limitId"].as_str().unwrap_or("codex") == "codex")
        })
        .ok_or("未返回 Codex 额度")?;
    let mut rows: Vec<_> = ["primary", "secondary"]
        .iter()
        .filter_map(|&key| {
            let val = &bucket[key];
            let used = val["usedPercent"].as_f64()?;
            Some(Window {
                minutes: val["windowDurationMins"].as_u64(),
                left: (100.0 - used).clamp(0.0, 100.0).round() as u8,
                reset: val["resetsAt"].as_i64(),
            })
        })
        .collect();
    rows.sort_by_key(|w| w.minutes);
    if rows.is_empty() {
        Err("暂无额度窗口")
    } else {
        Ok(rows)
    }
}

struct Rpc {
    input: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
}
impl Rpc {
    async fn send(&mut self, msg: Value) -> Result<()> {
        self.input
            .write_all(format!("{msg}\n").as_bytes())
            .await
            .map_err(|_| "CLI 写入失败")
    }
    async fn call(&mut self, id: u8, method: &str, params: Option<Value>) -> Result<Value> {
        let mut msg = json!({"id":id,"method":method});
        if let Some(p) = params {
            msg["params"] = p
        }
        self.send(msg).await?;
        while let Some(line) = self.output.next_line().await.map_err(|_| "CLI 读取失败")? {
            let Ok(reply) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if reply["id"] != id {
                continue;
            }
            if reply.get("error").is_some() {
                return Err("请检查登录及网络");
            }
            return reply.get("result").cloned().ok_or("CLI 响应异常");
        }
        Err("Codex 已断开")
    }
    async fn read(&mut self, profile: &mut Profile) -> Result<()> {
        self.call(
            1,
            "initialize",
            Some(json!({"clientInfo":{"name":"quota_paws","version":env!("CARGO_PKG_VERSION")}})),
        )
        .await?;
        self.send(json!({"method":"initialized"})).await?;
        let reply = self
            .call(2, "account/read", Some(json!({"refreshToken":false})))
            .await?;
        let account = &reply["account"];
        if account["type"] != "chatgpt" {
            return Err("未登录 ChatGPT");
        }
        profile.plan = account["planType"].as_str().unwrap_or("Codex").into();
        // 身份信息仅用于本次去重，绝不发送给 WebView。
        profile.identity = account["email"]
            .as_str()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(|v| {
                format!(
                    "{}:{}:{}",
                    v.to_lowercase(),
                    profile.plan,
                    account
                        .get("workspaceId")
                        .filter(|v| !v.is_null())
                        .or_else(|| account.get("accountId"))
                        .unwrap_or(&Value::Null)
                )
            });
        let limits = self.call(3, "account/rateLimits/read", None).await?;
        profile.cards = reset_cards(&limits);
        profile.windows = parse(&limits)?;
        profile.checked = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Ok(())
    }
}

async fn query(exe: &Path, dir: &Path, profile: &mut Profile) -> Result<()> {
    let cwd = tempfile::tempdir().map_err(|_| "临时目录不可用")?;
    let mut command = Command::new(exe);
    for (key, _) in env::vars_os() {
        let s = key.to_string_lossy();
        if s.starts_with("CODEX_") || s.starts_with("OPENAI_") || s == "CHATGPT_BASE_URL" {
            command.env_remove(key);
        }
    }
    let mut child = command
        .args(["app-server", "--listen", "stdio://"])
        .env("CODEX_HOME", dir)
        .current_dir(cwd.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "Codex 启动失败")?;
    let mut rpc = Rpc {
        input: child.stdin.take().unwrap(),
        output: BufReader::new(child.stdout.take().unwrap()).lines(),
    };
    let answer = timeout(Duration::from_secs(30), rpc.read(profile))
        .await
        .unwrap_or(Err("查询超时"));
    drop(rpc);
    let _ = child.kill().await;
    answer
}

fn unique(profiles: Vec<Profile>) -> Vec<Profile> {
    let mut out: Vec<Profile> = Vec::new();
    for p in profiles {
        if p.error == Some("未登录 ChatGPT") {
            continue;
        }
        if let Some(prev) = out
            .iter_mut()
            .find(|o| p.identity.is_some() && o.identity == p.identity)
        {
            if prev.error.is_some() && p.error.is_none() {
                *prev = p
            }
        } else {
            out.push(p)
        }
    }
    out
}

#[tauri::command]
pub async fn snapshot() -> Result<Vec<Profile>> {
    let root = PathBuf::from(env::var_os("HOME").ok_or("无法定位主目录")?);
    let exe = cli(&root).ok_or("未找到 Codex CLI")?;
    let mut jobs = Vec::new();
    let guard = std::sync::Arc::new(tokio::sync::Semaphore::new(3));
    for (name, dir) in discover(&root, env::var_os("CODEX_HOME").map(PathBuf::from)) {
        let exe = exe.clone();
        let guard = guard.clone();
        jobs.push(tokio::spawn(async move {
            let _permit = guard.acquire().await;
            let mut p = Profile {
                name,
                ..Default::default()
            };
            p.error = query(&exe, &dir, &mut p).await.err();
            p
        }));
    }
    let mut result = Vec::new();
    for job in jobs {
        result.push(job.await.map_err(|_| "读取任务中断")?)
    }
    Ok(unique(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_one_then_two_and_resolves_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::create_dir(dir.join(".codex")).unwrap();
        assert_eq!(discover(dir, None).len(), 1);
        fs::create_dir(dir.join(".codex-plus")).unwrap();
        fs::write(dir.join(".codex-plus/auth.json"), "{}").unwrap();
        std::os::unix::fs::symlink(dir.join(".codex-plus"), dir.join(".codex-alias")).unwrap();
        fs::create_dir(dir.join(".codex-cache")).unwrap();
        assert_eq!(discover(dir, Some(dir.join(".codex"))).len(), 2);
    }

    #[test]
    fn reset_cards_respect_missing_or_partial_data() {
        assert_eq!(reset_cards(&json!({"rateLimitResetCredits":null})), None);
        for count in [0, 2] {
            let limits = json!({"rateLimitResetCredits":{"availableCount":count,"credits":null}});
            assert_eq!(
                reset_cards(&limits),
                Some(Cards {
                    count,
                    expiries: vec![]
                })
            );
        }
        let limits = json!({"rateLimitResetCredits":{"availableCount":4,"credits":[
            {"id":"secret","status":"available","expiresAt":200},
            {"status":"used","expiresAt":9},
            {"status":"available","expiresAt":null},
            {"status":"available","expiresAt":100}
        ]}});
        assert_eq!(
            reset_cards(&limits),
            Some(Cards {
                count: 4,
                expiries: vec![100, 200]
            })
        );
    }

    #[test]
    fn reads_real_window_lengths() {
        let pro = json!({"rateLimits":{"primary":{"windowDurationMins":10080,"usedPercent":22,"resetsAt":1234}}});
        let rows = parse(&pro).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            (rows[0].minutes, rows[0].left, rows[0].reset),
            (Some(10080), 78, Some(1234))
        );
        let plus = json!({"rateLimitsByLimitId":{"codex":{"primary":{"windowDurationMins":300,"usedPercent":100},"secondary":{"windowDurationMins":10080,"usedPercent":0}}}});
        assert_eq!(
            parse(&plus)
                .unwrap()
                .iter()
                .map(|w| w.left)
                .collect::<Vec<_>>(),
            vec![0, 100]
        );
        assert!(
            parse(&json!({"rateLimits":{"limitId":"other","primary":{"usedPercent":1}}})).is_err()
        );
        assert!(parse(&json!({"rateLimits":{"primary":{}}})).is_err());
    }

    #[test]
    fn identity_does_not_leave_backend() {
        let profile = |identity: Option<&str>, error| Profile {
            identity: identity.map(str::to_owned),
            error,
            ..Default::default()
        };
        let list = unique(vec![
            profile(Some("private1"), Some("离线")),
            profile(Some("private1"), None),
            profile(Some("private2"), None),
            profile(None, Some("未登录 ChatGPT")),
        ]);
        assert_eq!(list.len(), 2);
        assert!(list[0].error.is_none());
        assert!(!serde_json::to_string(&list).unwrap().contains("private"));
        assert_eq!(
            unique(vec![profile(None, None), profile(None, None)]).len(),
            2
        );
    }

    #[tokio::test]
    #[ignore = "requires local Codex logins"]
    async fn read_local() {
        let result = snapshot().await.unwrap();
        println!("{}", serde_json::to_string(&result).unwrap());
        assert!(!result.is_empty() && result.iter().all(|p| !p.windows.is_empty()));
    }
}
