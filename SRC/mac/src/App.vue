<script setup>
import {computed, onMounted, ref} from 'vue'
import {invoke} from '@tauri-apps/api/core'
import Kitten from './Kitten.vue'
import {layout, win} from './window.js'
import {clock, deadline, expiresSoon} from './dates.js'
import './style.css'

const profiles=ref([]), busy=ref(false), message=ref('正在找 Codex…')
const pin=ref(localStorage.getItem('pin')!=='false')
const now=ref(Date.now()), menu=ref(null), details=ref(null)
const cats=computed(()=>profiles.value.length ? profiles.value :
  [{name:'Codex',windows:[],error:message.value,plan:''}])
const title=p=>p.name==='.codex'?'默认':p.name.replace(/^\.codex-/,'')
function stamp(timestamp){
  const {day,time}=deadline(timestamp,now.value)
  return day+' '+time
}
const cardTitle=p=>p.cards?'重置卡 '+p.cards.count+' 张':'重置卡 暂无数据'
const soonCount=p=>p.cards?.expiries.filter(t=>expiresSoon(t,now.value)).length||0
const due=(p,since=0)=>[...p.windows.map(w=>w.reset),...(p.cards?.expiries??[])]
  .some(t=>t>since && t*1000<=now.value)
const stale=p=>p.error || now.value-p.checked*1000>420000 || due(p)
const low=p=>p.windows.some(w=>w.left<=5)
const color=w=>w.left<=5?'#ff838f':w.left<=20?'#ffcb70':w.minutes===10080?'#9bbfff':'#68e6c8'

let next=0
async function refresh(){
  menu.value=null
  if(busy.value)return
  const count=cats.value.length
  busy.value=true
  if(!profiles.value.length)message.value='正在查询…'
  try {
    const data=await invoke('snapshot')
    const previous=profiles.value
    profiles.value=data.map(p=>{
      const last=previous.find(v=>v.name===p.name && v.windows.length && (!p.plan || v.plan===p.plan))
      return p.error && last ? {...last,error:p.error}:p
    })
    message.value='请先登录 Codex'
  } catch(error){
    message.value=String(error)
    profiles.value=profiles.value.map(p=>({...p,error:message.value}))
  } finally {
    busy.value=false
    now.value=Date.now()
    next=now.value+180000
    if (count!==cats.value.length) await layout(cats.value.length)
  }
}
async function togglePin(){
  menu.value=null
  await win.setAlwaysOnTop(!pin.value)
  pin.value=!pin.value
  localStorage.setItem('pin',String(pin.value))
}
function drag(event){
  if (event.button!==0 || event.ctrlKey || event.target.closest('button')) return
  menu.value=null
  win?.startDragging()
}
function showMenu(name) {
  details.value=null
  menu.value=menu.value===name?null:name
}
function toggle(p){
  if(menu.value){menu.value=null;return}
  if(!p.windows.length){refresh();return}
  details.value=details.value===p.name?null:p.name
}
onMounted(async()=>{
  if (!win) {message.value='请打开 macOS 应用';return}
  window.addEventListener('blur',()=>menu.value=null)
  window.addEventListener('keydown',e=>{if(e.key==='Escape')menu.value=details.value=null})
  try {
    await win.setAlwaysOnTop(pin.value)
    await layout(1)
  } catch {await win.show()}
  refresh()
  setInterval(()=>{
    now.value=Date.now()
    const justExpired=profiles.value.some(p=>!p.error && due(p,p.checked))
    if(!busy.value && (now.value>=next || justExpired))refresh()
  },10000)
})
</script>

<template>
  <main @mousedown="drag" @contextmenu.prevent>
    <article v-for="(p,i) in cats" :key="p.name" @contextmenu.prevent="showMenu(p.name)">
      <Kitten :blue="i%2===1" :sleepy="!!stale(p)||low(p)" />
      <div class="handle" title="按住猫咪拖动 · 右键打开菜单"></div>
      <section>
        <header :title="p.name+' · '+p.plan">
          <span>{{title(p)}}</span>
          <small v-if="p.windows.length && stale(p)" class="old">旧数据</small>
          <small v-else :class="{cool:i%2}">{{p.plan}}</small>
          <button class="more" aria-label="菜单" title="菜单" @click="showMenu(p.name)">•••</button>
        </header>
        <div v-if="menu===p.name" class="actions">
          <button :disabled="busy" @click="refresh">{{busy?'读取中…':'刷新额度'}}</button>
          <button @click="togglePin">{{pin?'取消置顶':'保持置顶'}}</button>
          <button @click="win.close()">退出</button>
        </div>
        <button v-else-if="!p.windows.length" class="empty" @click="refresh" :disabled="busy">
          {{p.error}}<small v-if="!busy">点击重试</small>
        </button>
        <button v-else-if="details===p.name" class="details" @click="toggle(p)" title="点按返回">
          <strong>{{cardTitle(p)}}</strong>
          <div class="expiries">
            <span v-if="!p.cards">接口未提供重置卡信息</span>
            <span v-else-if="p.cards.count===0">暂无可用重置卡</span>
            <template v-else>
              <div v-for="(t,k) in p.cards.expiries" :key="k" :class="{soon:expiresSoon(t,now)}">
                {{stamp(t)}} {{t*1000<=now?'已到期':'到期'}}
              </div>
              <div v-if="p.cards.count>p.cards.expiries.length">
                {{p.cards.count-p.cards.expiries.length}} 张未提供到期时间
              </div>
            </template>
          </div>
          <small>{{p.error||('更新于 '+clock(new Date(p.checked*1000)))}} · 返回</small>
        </button>
        <button v-else class="summary" @click="toggle(p)" :title="(p.error||'额度重置时间')+' · 点按查看重置卡详情'">
          <div class="gauges" :class="{dim:stale(p)}">
            <div v-for="(w,j) in p.windows" :key="j" class="meter" :class="{single:p.windows.length===1}">
              <svg viewBox="0 0 52 52">
                <circle cx="26" cy="26" r="22" stroke="#ffffff20"/>
                <circle cx="26" cy="26" r="22" :stroke="color(w)" transform="rotate(-90 26 26)"
                  :stroke-dasharray="(138.23*w.left/100)+' 139'" :stroke-linecap="w.left?'round':'butt'"/>
                <text x="26" y="30" text-anchor="middle">{{w.left}}%</text>
              </svg>
              <time>
                <span>{{deadline(w.reset,now).day}}</span>
                <b>{{deadline(w.reset,now).time}}</b>
              </time>
            </div>
          </div>
          <div class="cards" :class="{available:p.cards?.count>0 && !stale(p)}">
            <svg width="15" height="13" viewBox="0 0 18 14" fill="none" stroke="currentColor" stroke-width="1.4">
              <path d="M2 1.5h14q1 0 1 1V5a2 2 0 0 0 0 4v2.5q0 1-1 1H2q-1 0-1-1V9a2 2 0 0 0 0-4V2.5q0-1 1-1Z"/>
              <path d="M6 3v8" stroke-dasharray="2 1"/>
            </svg>
            {{cardTitle(p)}}
            <span v-if="!stale(p)&&soonCount(p)" class="badge">{{soonCount(p)}} 张临期</span>
          </div>
        </button>
        <i v-if="busy"></i>
      </section>
    </article>
  </main>
</template>
