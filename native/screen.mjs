import { networks, account, fresh, payment } from './wallet.mjs'
import qr from '../ui/vendor/qrcode-generator.mjs'
const esc = (x) =>
  String(x)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
const units = (n) =>
  (n / 1e8).toLocaleString('en-US', { maximumFractionDigits: 8 })
const decimal = (n) => (n / 1e8).toFixed(8).replace(/\.?0+$/, '')
function parse(s) {
  if (!/^\d{1,6}(\.\d{1,8})?$/.test(s))
    throw Error('Enter a positive amount with at most eight decimals.')
  const [w, f = ''] = s.split('.')
  const n = Number(w + f.padEnd(8, '0'))
  if (!n) throw Error('Enter a positive amount')
  return n
}
const text = new TextEncoder()
async function secret(pass, salt) {
  if (pass.length < 10)
    throw Error('Use at least 10 characters for your backup password.')
  const k = await crypto.subtle.importKey(
    'raw',
    text.encode(pass),
    'PBKDF2',
    false,
    ['deriveKey'],
  )
  return crypto.subtle.deriveKey(
    { name: 'PBKDF2', salt, iterations: 600000, hash: 'SHA-256' },
    k,
    { name: 'AES-GCM', length: 256 },
    false,
    ['encrypt', 'decrypt'],
  )
}
const b64 = (a) => btoa(String.fromCharCode(...new Uint8Array(a)))
const bytes = (s) => Uint8Array.from(atob(s), (x) => x.charCodeAt(0))
export async function backup(seed, coin, pass) {
  const salt = crypto.getRandomValues(new Uint8Array(16)),
    iv = crypto.getRandomValues(new Uint8Array(12))
  const aad = 'wallet-regtest-v1/' + coin
  const blob = await crypto.subtle.encrypt(
    { name: 'AES-GCM', iv, additionalData: text.encode(aad) },
    await secret(pass, salt),
    text.encode(seed),
  )
  return [aad, b64(salt), b64(iv), b64(blob)].join('.')
}
export async function restore(code, coin, pass) {
  if (code.length > 512) throw Error('Unknown backup')
  const [aad, salt, iv, blob] = code.trim().split('.')
  if (aad !== 'wallet-regtest-v1/' + coin)
    throw Error('Use a backup for the selected test network')
  const s = await crypto.subtle.decrypt(
    { name: 'AES-GCM', iv: bytes(iv), additionalData: text.encode(aad) },
    await secret(pass, bytes(salt)),
    bytes(blob),
  )
  return new TextDecoder().decode(s)
}
function barcode(value) {
  const q = qr(0, 'M')
  q.addData(value, 'Byte')
  q.make()
  return q.createSvgTag({ cellSize: 4, margin: 16, scalable: true })
}
export async function showWallet(
  root,
  { coin, session, request, marketURL, switchURL },
) {
  const title = networks[coin].title,
    unit = coin.toUpperCase(),
    fee = networks[coin].fee
  const key = 'regtest-wallet/' + session + '/' + coin
  let seed = sessionStorage.getItem(key) || fresh(),
    w,
    s,
    page = 'overview',
    busy = false
  let index = Number(sessionStorage.getItem(key + '-index') || 0)
  const $ = (id) => root.querySelector('#' + id)
  const cmd = (kind, data = {}) => request({ kind, ...data })
  const btn = (id, t, cls = 'pill') =>
    `<button type="button" class="${cls}" data-wallet="${id}">${esc(t)}</button>`
  const info = (k, v) =>
    `<div class="row activity"><span>${esc(k)}</span><b>${esc(v)}</b></div>`
  async function connect(newSeed) {
    const candidate = account(newSeed, coin)
    const scripts = Array.from({ length: 6 }, (_, i) => candidate.output(i))
    const state = await cmd('connect', { scripts })
    w = candidate
    seed = newSeed
    s = state
    sessionStorage.setItem(key, seed)
  }
  function audit() {
    const title = s.history.length ? 'Activity' : 'No wallet transactions yet'
    return `<h3>${title}</h3>${s.history
      .map(
        (
          t,
        ) => `<details><summary class="row activity"><span>${t.net > 0 ? 'Received' : t.net < 0 ? 'Sent' : 'Internal'} · ${new Date(t.time * 1000).toLocaleTimeString()}</span><b class="${t.net > 0 ? 'green' : 'red'}">${units(t.net)} ${unit}</b></summary>
    <p>${t.confirmations} confirmations</p><small>Transaction ID</small><code>${t.id}</code><small>Block</small><code>${t.block}</code></details>`,
      )
      .join('')}
    <details><summary>Unspent outputs · ${s.utxos.length}</summary>${s.utxos.map((u) => info(u.txid.slice(0, 12) + '… / ' + u.vout, units(u.value) + ' ' + unit)).join('')}</details>`
  }
  function body() {
    if (page === 'overview')
      return `<h3>Available to send</h3><h1 id="balance">${units(s.balance)} ${unit}</h1>
    <div class="trade-buttons">${btn('send', 'Send', 'pill green')}${btn('receive', 'Receive')}${!s.funded ? btn('faucet', 'Get test coins') : ''}</div>
    ${info('Bridge balance', units(s.credit) + ' ' + unit)}${info('Native trade pending', units(s.held) + ' ' + unit)}
    <div class="trade-buttons">${btn('deposit', 'Move in')}${btn('withdraw', 'Move out')}<a href="${marketURL}" class="accent">Trade for PSI →</a></div>
    <p>These regtest coins only exist while the local nodes run. This browser holds the test key in this tab. Bridge credit belongs to the signed-in test account.</p>
    <details><summary>Bridge history · ${s.log.length}</summary>${s.log.map((t) => info(t.kind + ' · ' + t.id.slice(0, 12) + '…', units(t.net) + ' ' + unit)).join('')}</details>`
    if (page === 'receive')
      return `<h3>Receive ${unit}</h3><p>Only use this address on the ${title} regtest.</p>
    <div class="qr">${barcode(s.addresses[index])}</div><code id="walletAddress">${s.addresses[index]}</code>
    <div class="trade-buttons">${btn('copy', 'Copy address')}${btn('next', 'Next address')}</div><small>${w.path}/0/${index} · Address ${index + 1} of 6</small>`
    if (page === 'relay')
      return `<h3>Selected chain · ${unit}</h3><p>Five newest headers from the local full node. The bridge checks transaction inclusion after two confirmations.</p>
    ${s.headers.map((h) => `<details><summary>Block ${h.height} · ${h.id.slice(0, 15)}…</summary><small>Block ID</small><code>${h.id}</code><small>Merkle root</small><code>${h.root}</code></details>`).join('')}`
    if (page === 'settings')
      return `<h3>Test wallet backup</h3><p>Back up this network's test key with a password. Restoring replaces the six addresses in this tab. It cannot restore a reset chain or move bridge credit between accounts.</p>
     <label class="field">Password<input type="password" id="password" autocomplete="new-password"></label>
     <textarea id="backup" aria-label="Encrypted backup" maxlength="512" placeholder="Encrypted test backup"></textarea>
     <div class="trade-buttons">${btn('encrypt', 'Create backup')}${btn('import', 'Restore backup')}</div>`
    const out = page === 'withdraw',
      send = page === 'send'
    return `<h3>${out ? 'Move out of the bridge' : send ? 'Send ' + unit : 'Move into the bridge'}</h3>
    <p>${out ? 'Withdraw to your first receive address. The network fee comes out of the withdrawal.' : send ? 'Send to a P2PKH address on this test network only. Check the network with your recipient.' : 'Send to the test bridge for account credit. Pit can trade directly from your wallet.'}</p>
    ${send ? '<label class="field">To<input id="recipient" placeholder="Regtest address" autocomplete="off"></label>' : `<code>${out ? s.addresses[0] : s.bridgeAddress}</code>`}
    <label class="field">Amount<input id="sendValue" inputmode="decimal" placeholder="0.00"><span>${unit}</span></label>
    ${info('Available', units(out ? s.credit : s.balance) + ' ' + unit)}${info('Network fee', units(fee) + ' ' + unit)}
    <div class="trade-buttons">${btn('all', 'Use maximum')}${btn('submit', send ? 'Send ' + unit : out ? 'Withdraw ' + unit : 'Deposit ' + unit, 'pill green')}</div>`
  }
  function render() {
    root.innerHTML = `<div class="wallet-window"><div class="row wallet-head"><div><h2>${title} wallet</h2><small>Regtest · Block ${s.headers[0].height}</small></div>
   <a class="accent" href="${marketURL}">Back to Pit →</a></div>
   <div class="trade-buttons">${Object.keys(networks)
     .map(
       (c) =>
         `<a class="pill ${coin === c ? 'green' : ''}" href="${switchURL(c)}">${c.toUpperCase()}</a>`,
     )
     .join('')}
   ${btn('overview', 'Overview')}${btn('relay', 'Relay')}${btn('settings', 'Backup')}${btn('refresh', 'Refresh')}</div>
   <div id="walletStatus" role="status"></div><div class="wallet-split"><section class="panel">${body()}</section><section class="panel">${audit()}</section></div></div>`
  }
  async function perform(op) {
    if (busy) return
    busy = true
    try {
      const status = (t) => {
        $('walletStatus').textContent = t
      }
      if (op === 'all') {
        $('sendValue').value = decimal(
          Math.max(0, page === 'withdraw' ? s.credit : s.balance - fee),
        )
        return
      }
      if (op === 'next') {
        index = (index + 1) % 6
        sessionStorage.setItem(key + '-index', index)
        render()
        return
      }
      if (op === 'copy') {
        await navigator.clipboard.writeText(s.addresses[index])
        status('Copied')
        return
      }
      if (op === 'encrypt') {
        $('backup').value = await backup(seed, coin, $('password').value)
        $('password').value = ''
        status('Copy and save this encrypted test backup.')
        return
      }
      if (op === 'import') {
        await connect(
          await restore($('backup').value, coin, $('password').value),
        )
        page = 'overview'
        render()
        status('Recovered test wallet')
        return
      }
      if (op === 'refresh') {
        s = await cmd('snapshot')
        render()
        return
      }
      if (op !== 'submit' && op !== 'faucet') {
        page = op
        render()
        return
      }
      const args = { revision: s.revision }
      if (op === 'submit') {
        args.value = parse($('sendValue').value.trim())
        if (page !== 'withdraw') {
          let script = s.bridgeScript
          if (page === 'send') {
            args.address = $('recipient').value.trim()
            script = await cmd('destination', { address: args.address })
          }
          const tx = payment(w, coin, s.utxos, script, args.value)
          if (tx.fee !== fee)
            throw Error('Change would be dust. Use maximum or send less.')
          args.raw = tx.raw
        }
      }
      status('Broadcasting and verifying two confirmations…')
      s = await cmd(op === 'faucet' ? op : page, args)
      page = 'overview'
      render()
      status('Confirmed on ' + title + ' regtest')
    } catch (e) {
      if ($('walletStatus')) $('walletStatus').textContent = e.message
    } finally {
      busy = false
    }
  }
  root.innerHTML = '<div class="empty">Reading test wallet…</div>'
  await connect(seed)
  root.onclick = (e) => {
    const action = e.target.closest('[data-wallet]')?.dataset.wallet
    if (action) perform(action)
  }
  render()
}
