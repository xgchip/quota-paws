import {getCurrentWindow, availableMonitors, primaryMonitor, LogicalSize, PhysicalPosition} from '@tauri-apps/api/window'
import {isTauri} from '@tauri-apps/api/core'

export const win = isTauri() ? getCurrentWindow() : null
let active = false
let saveTimer

export async function layout(count) {
  if (!win) return
  const width = 164 * Math.min(2, Math.max(1,count))
  const height = Math.ceil(Math.max(count,1)/2) * 222
  const screens = await availableMonitors()
  const stored = JSON.parse(localStorage.getItem('anchor') || 'null')
  const prev = active ? await win.outerPosition() : stored
  const monitor = screens.find(({position:p,size:s}) => prev &&
    prev.x>=p.x && prev.x<p.x+s.width && prev.y>=p.y && prev.y<p.y+s.height) || await primaryMonitor() || screens[0]
  if (!monitor) return win.show()
  const {position:p, size:s} = monitor.workArea || monitor
  const scale = monitor.scaleFactor
  const right = p.x+s.width - Math.round(width * scale)
  const bottom = p.y+s.height - Math.round(height * scale)
  const x = Math.max(p.x, Math.min(prev?.x ?? right-32*scale, right))
  const y = Math.max(p.y, Math.min(prev?.y ?? bottom-32*scale, bottom))
  await win.setPosition(new PhysicalPosition(Math.round(x),Math.round(y)))
  await win.setSize(new LogicalSize(width, height))
  if (!active) {
    await win.show()
    active=true
    await win.onMoved(({payload:{x,y}}) => {
      clearTimeout(saveTimer)
      saveTimer=setTimeout(()=>localStorage.setItem('anchor',JSON.stringify({x,y})),120)
    })
  }
}
