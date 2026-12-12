const pad=n=>String(n).padStart(2,'0')
export const clock=d=>pad(d.getHours())+':'+pad(d.getMinutes())
export function deadline(timestamp,now) {
  if (!timestamp) return {day:'待定',time:'—'}
  const date=new Date(timestamp*1000)
  const today=new Date(now)
  const tomorrow=new Date(now)
  tomorrow.setDate(today.getDate()+1)
  const day=date.toDateString()===today.toDateString()?'今天':
    date.toDateString()===tomorrow.toDateString()?'明天':
    (date.getMonth()+1)+'/'+date.getDate()
  return {day,time:clock(date)}
}
export function expiresSoon(t,now){
  return t*1000>now && t*1000-now<=86400000
}
