import assert from 'node:assert/strict'
import { test } from 'node:test'
import {
  account,
  fresh,
  networks,
  payment,
  pairSpends,
  verifyReturn,
} from './wallet.mjs'
import { nativeBridge } from './bridge.mjs'
test('recover separate regtest keys from a test backup', () => {
  const seed = fresh(),
    scripts = new Set()
  for (const coin of Object.keys(networks)) {
    const a = account(seed, coin)
    assert.equal(a.output(0), account(seed, coin).output(0))
    assert.notEqual(a.output(0), a.output(1))
    scripts.add(a.output(0))
  }
  assert.equal(scripts.size, 3)
})
test(
  'three wallets send, bridge, withdraw and settle both native paths',
  { skip: !process.env.PIT_COINS },
  async () => {
    const { isolatedNodes } = await import(process.env.RELAY + '/nodes.mjs')
    const { relay } = await import(process.env.RELAY + '/relay.mjs')
    const { verify } = await import(process.env.PIT + '/node/bitcoin.mjs')
    const { rpc, close } = await isolatedNodes(process.env.PIT_COINS)
    try {
      for (const coin of Object.keys(networks)) {
        const n = await nativeBridge(relay(coin, rpc), verify)
        const w = account(fresh(), coin),
          v = account(fresh(), coin)
        const scripts = (u) => Array.from({ length: 6 }, (_, i) => u.output(i))
        await n.connect('1', scripts(w))
        await n.connect('2', scripts(v))
        const start = await n.snapshot('1')
        const funds = await n.action('1', {
          kind: 'faucet',
          revision: start.revision,
        })
        assert.equal(funds.balance, networks[coin].faucet * 1e8)
        const value = 50000000
        const send = payment(w, coin, funds.utxos, v.output(0), value)
        const dest = (await n.snapshot('2')).addresses[0]
        const sent = await n.action('1', {
          kind: 'send',
          raw: send.raw,
          revision: funds.revision,
          value,
          address: dest,
        })
        assert.equal((await n.snapshot('2')).balance, value)
        const tx = payment(w, coin, sent.utxos, sent.bridgeScript, value)
        const move = {
          kind: 'deposit',
          revision: sent.revision,
          raw: tx.raw,
          value,
        }
        const credited = await n.action('1', move)
        assert.equal(credited.credit, value)
        await assert.rejects(n.action('1', move))
        const after = await n.action('1', {
          kind: 'withdraw',
          revision: credited.revision,
          value: 10000000,
        })
        assert.equal(after.credit, value - 10000000)
        const withdrawn = await n.action('1', {
          kind: 'withdraw',
          revision: after.revision,
          value: after.credit,
        })
        assert.equal(withdrawn.credit, 0)
        for (const cancel of [true, false]) {
          const { raw, offer } = pairSpends(
            w,
            coin,
            await n.snapshot('1'),
            v.output(0),
            20000000,
          )
          assert.throws(() =>
            verifyReturn({ ...offer, value: offer.value + 1 }, coin),
          )
          const s = await n.prepare({
            seller: '1',
            buyer: '2',
            amount: 20000000,
            offer,
          })
          await n.ready(s)
          n.hold(s)
          assert.equal((await n.snapshot('1')).credit, 0)
          await assert.rejects(n.ready(s))
          await assert.rejects(n.broadcast(s, false, offer.refund))
          await assert.rejects(n.broadcast(s, true))
          if (cancel) await n.mine(6)
          s.txid = await n.broadcast(s, cancel, raw)
          await n.mine(2)
          const { result } = await n.evidence(s, s.txid)
          assert.equal(result, cancel ? 'refunded' : 'paid')
          n.finish(s, result)
          assert.throws(() => n.finish(s, result))
        }
        assert.equal((await n.snapshot('2')).balance, value + 20000000)
        assert.equal((await n.snapshot('1')).credit, 0)
        console.log(coin, 'wallet, bridge, recovery and native payout passed')
      }
    } finally {
      await close()
    }
  },
)
