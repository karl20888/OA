#!/usr/bin/env node
// 使用手册截图生成器：裸 CDP 驱动系统 google-chrome（零 npm 依赖，node>=22 自带 fetch/WebSocket）。
// 前置：本地 dev 服务已起（前端 5180 / 后端 8080），登录验证码关闭（sys.login.captcha=0，默认）。
// 用法：node scripts/gen-help-shots.mjs [only=shot1,shot2]
//   only= 仅截指定 shot（调试用）；不带则全量。
// 输出：oa-web/public/help/<shot>.png（手册 <img src="/help/<shot>.png">）。

import { spawn } from 'node:child_process'
import { writeFileSync, mkdirSync, copyFileSync, existsSync } from 'node:fs'
import { setTimeout as sleep } from 'node:timers/promises'

const FE = 'http://127.0.0.1:5180'
const API = 'http://127.0.0.1:8080/api/v1'
const OUT = 'oa-web/public/help'
const PORT = 9456
const CHROME = ['/usr/bin/google-chrome-stable', '/usr/bin/google-chrome'].find(existsSync)
const VIEW = { w: 1440, h: 960 }

const onlyArg = (process.argv.find(a => a.startsWith('only=')) || '').slice(5)
const ONLY = onlyArg ? new Set(onlyArg.split(',').map(s => s.trim()).filter(Boolean)) : null

// 页面清单：{ path, shot, wait?, tabs?:[{click,shot,wait?}] }
const PAGES = [
  { path: '/portal', shot: 'workbench-grid', wait: 4000 },
  { path: '/system/settings', shot: 'settings' },
  { path: '/org/users', shot: 'users' },
  { path: '/org/depts', shot: 'depts' },
  { path: '/org/positions', shot: 'positions' },
  { path: '/org/roles', shot: 'roles' },
  { path: '/org/orgchart', shot: 'orgchart', wait: 4000 },
  { path: '/system/logs', shot: 'logs' },
  { path: '/system/perm-audit', shot: 'perm-audit' },
  { path: '/notifications', shot: 'notifications' },
  { path: '/user/preferences', shot: 'preferences' },
  { path: '/announcements', shot: 'announcements' },
  { path: '/bigscreen', shot: 'bigscreen', wait: 4000 },
  // 流程审批
  { path: '/flow/designer', shot: 'designer', wait: 4000 },
  { path: '/flow/todo', shot: 'todo' },
  { path: '/flow/apply', shot: 'apply' },
  { path: '/flow/cc', shot: 'cc' },
  { path: '/flow/started', shot: 'started' },
  { path: '/flow/forms', shot: 'forms' },
  { path: '/flow/delegates', shot: 'delegates' },
  { path: '/flow/admin-dashboard', shot: 'dashboard', wait: 4000 },
  // 公文 + 知识库（doc 页内切「归档」tab）
  { path: '/doc/documents', shot: 'doc', tabs: [{ click: '归档', shot: 'doc-archive' }] },
  { path: '/doc/knowledge', shot: 'knowledge' },
  // 行政办公（单页多 tab：默认=会议，切印章/车辆/任务）
  { path: '/office', shot: 'office', tabs: [
    { click: '印章', shot: 'office-seal' },
    { click: '车辆', shot: 'office-vehicle' },
    { click: '任务', shot: 'office-task' },
  ] },
  // 人事 / 资产 / 集成
  { path: '/hr/employees', shot: 'hr' },
  { path: '/asset/ledger', shot: 'asset' },
  { path: '/integ', shot: 'integ' },
]

const want = (shot) => !ONLY || ONLY.has(shot)

let msgId = 0
const pending = new Map()
let ws

function send(method, params = {}) {
  return new Promise((resolve, reject) => {
    const id = ++msgId
    pending.set(id, { resolve, reject })
    ws.send(JSON.stringify({ id, method, params }))
    setTimeout(() => { if (pending.has(id)) { pending.delete(id); reject(new Error('CDP timeout ' + method)) } }, 30000)
  })
}

// 自适应等待：整页冷加载（dev 首访要编译 chunk），轮询主内容元素出现且文本长度稳定才返回。
async function navigate(path, maxWait = 18000) {
  await send('Page.navigate', { url: FE + path })
  const deadline = Date.now() + maxWait
  let last = -1
  while (Date.now() < deadline) {
    await sleep(700)
    let v = 0
    try {
      const { result } = await send('Runtime.evaluate', { returnByValue: true,
        expression: `(()=>{const m=document.querySelector('.page-header,.oa-card,.wizard-page,.vgl-item,canvas,.el-table,.help-page,.login,[class*="login"]');const len=(document.body.innerText||'').trim().length;return (m&&len>20)?len:0})()` })
      v = result?.value || 0
    } catch { /* ignore */ }
    if (v > 0 && v === last) { await sleep(500); return } // 连续两次稳定 → 渲染完成
    last = v
  }
  await sleep(800) // 兜底
}

async function shoot(shot) {
  const { data } = await send('Page.captureScreenshot', { format: 'png' })
  writeFileSync(`${OUT}/${shot}.png`, Buffer.from(data, 'base64'))
  console.log('  ✓', shot + '.png')
}

async function clickTabByText(text) {
  const expr = `(() => { const t = [...document.querySelectorAll('.el-tabs__item')].find(e => e.textContent.includes(${JSON.stringify(text)})); if (t) { t.click(); return true } return false })()`
  const { result } = await send('Runtime.evaluate', { expression: expr, returnByValue: true })
  return result?.value === true
}

async function main() {
  if (!CHROME) throw new Error('找不到 google-chrome')
  mkdirSync(OUT, { recursive: true })

  // 1) 登录拿 token / user
  console.log('· 登录 admin …')
  const r = await fetch(`${API}/auth/login`, {
    method: 'POST', headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ username: 'admin', password: 'Admin@123456' }),
  })
  const j = await r.json()
  if (j.code !== 0) throw new Error('登录失败（验证码可能开启？）：' + JSON.stringify(j))
  const { accessToken, refreshToken, user } = j.data
  console.log('  token ok, user =', user.username, user.roles)

  // 2) 起 chrome（headless=new 真实渲染；--no-sandbox 适配 WSL）
  console.log('· 启动 chrome …')
  const chrome = spawn(CHROME, [
    '--headless=new', `--remote-debugging-port=${PORT}`, '--no-sandbox', '--disable-gpu',
    '--disable-dev-shm-usage', '--hide-scrollbars', '--force-device-scale-factor=1',
    `--window-size=${VIEW.w},${VIEW.h}`, '--user-data-dir=/tmp/oa-shot-profile', 'about:blank',
  ], { stdio: 'ignore' })

  try {
    // 拿 page target 的 ws
    let pageWs
    for (let i = 0; i < 60; i++) {
      try {
        const list = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json()
        const page = list.find(t => t.type === 'page' && t.webSocketDebuggerUrl)
        if (page) { pageWs = page.webSocketDebuggerUrl; break }
      } catch { /* not ready */ }
      await sleep(300)
    }
    if (!pageWs) throw new Error('chrome devtools 未就绪')

    ws = new WebSocket(pageWs)
    ws.onmessage = (e) => {
      const m = JSON.parse(e.data)
      if (m.id && pending.has(m.id)) {
        const { resolve, reject } = pending.get(m.id); pending.delete(m.id)
        m.error ? reject(new Error(m.error.message)) : resolve(m.result)
      }
    }
    await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej })
    await send('Page.enable'); await send('Runtime.enable')

    // 3) 注入登录态（先到同源页，再写 localStorage）
    await navigate('/login')
    await send('Runtime.evaluate', { expression:
      `localStorage.setItem('oa.token', ${JSON.stringify(accessToken)});` +
      `localStorage.setItem('oa.user', ${JSON.stringify(JSON.stringify(user))});` +
      `localStorage.setItem('oa.refresh', ${JSON.stringify(refreshToken)});` })

    // 4) 遍历页面
    let ok = 0, fail = 0
    for (const p of PAGES) {
      const need = want(p.shot) || (p.tabs || []).some(t => want(t.shot))
      if (!need) continue
      try {
        console.log('·', p.path)
        await navigate(p.path)
        if (want(p.shot)) { await shoot(p.shot); ok++ }
        for (const tab of p.tabs || []) {
          if (!want(tab.shot)) continue
          const clicked = await clickTabByText(tab.click)
          if (!clicked) { console.log('  ! 未找到 tab：', tab.click); fail++; continue }
          await sleep(tab.wait || 1600)
          await shoot(tab.shot); ok++
        }
      } catch (e) { console.log('  ✗', p.shot, String(e).slice(0, 120)); fail++ }
    }

    // 5) 向导案例图：用向导界面（designer）兜底，便于手册展示「向导长什么样」
    for (const s of ['wizard-leave', 'wizard-expense']) {
      if (want(s) && existsSync(`${OUT}/designer.png`)) { copyFileSync(`${OUT}/designer.png`, `${OUT}/${s}.png`); console.log('  ✓', s + '.png (= designer)') }
    }

    // 6) 登出态截 login
    if (want('login')) {
      try {
        await send('Runtime.evaluate', { expression: `localStorage.clear()` })
        await navigate('/login')
        await shoot('login'); ok++
      } catch (e) { console.log('  ✗ login', String(e).slice(0, 120)); fail++ }
    }

    console.log(`\n完成：成功 ${ok} 张，失败 ${fail} 张。输出目录 ${OUT}/`)
  } finally {
    try { ws?.close() } catch { /* */ }
    chrome.kill('SIGKILL')
  }
}

main().catch((e) => { console.error('FATAL:', e); process.exit(1) })
