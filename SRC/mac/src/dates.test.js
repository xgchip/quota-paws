import {test} from 'node:test'
import assert from 'node:assert/strict'
import {deadline,expiresSoon} from './dates.js'

const now = new Date(2026,11,31,23,45).getTime()
test('按本地日历区分跨年、午夜和未知时间',()=>{
  assert.deepEqual(deadline(now/1000,now),{day:'今天',time:'23:45'})
  assert.deepEqual(deadline(now/1000+1200,now),{day:'明天',time:'00:05'})
  assert.deepEqual(deadline(now/1000+90000,now),{day:'1/2',time:'00:45'})
  assert.deepEqual(deadline(null,now),{day:'待定',time:'—'})
})
test('临期只统计未来 24 小时内到期的卡',()=>{
  for (const [s,flag] of [[-1,false],[0,false],[1,true],[86400,true],[86401,false]]){
    assert.equal(expiresSoon(now/1000+s,now),flag)
  }
})
