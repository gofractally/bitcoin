// Regtest P2PKH accounts using the Bitcoin wallet's pinned key and transaction libraries.
import { HDKey } from '../ui/vendor/scure--bip32.mjs'
import { hex } from '../ui/vendor/scure--base.mjs'
import { Transaction, Script, p2pkh } from '../ui/vendor/scure--btc-signer.mjs'
import { signECDSA } from '../ui/vendor/scure--btc-signer--utils.mjs'
import { secp256k1 } from '../ui/vendor/noble--curves--secp256k1.mjs'
export const networks = Object.freeze({
  doge: {
    title: 'Dogecoin',
    index: 3,
    fee: 1000000,
    dust: 1000000,
    faucet: 100,
  },
  ltc: { title: 'Litecoin', index: 2, fee: 5000, dust: 10000, faucet: 5 },
  bch: { title: 'Bitcoin Cash', index: 145, fee: 1800, dust: 1000, faucet: 2 },
})
export const fresh = () =>
  hex.encode(crypto.getRandomValues(new Uint8Array(32)))
const check = (ok, message = 'Invalid wallet request') => {
  if (!ok) throw Error(message)
}
export function account(seed, coin) {
  check(
    Object.hasOwn(networks, coin) && /^[0-9a-f]{64}$/.test(seed),
    'Invalid regtest backup',
  )
  const path = "m/44'/1'/" + networks[coin].index + "'"
  const root = HDKey.fromMasterSeed(hex.decode(seed)).derive(path)
  function key(i) {
    check(Number.isSafeInteger(i) && i >= 0 && i < 10000)
    return root.deriveChild(0).deriveChild(i)
  }
  const output = (i) => hex.encode(p2pkh(key(i).publicKey).script)
  function spend(inputs, outputs, lockTime = 0) {
    const tx = new Transaction({ version: 2, lockTime })
    check(inputs.length > 0 && inputs.length <= 64 && outputs.length > 0)
    let left = 0n
    for (const u of inputs) {
      check(
        Number.isSafeInteger(u.value) &&
          u.value > 0 &&
          output(u.index) === u.script,
        'Unrecognized input',
      )
      tx.addInput({
        txid: u.txid,
        index: u.vout,
        sequence: lockTime ? 0xfffffffe : 0xffffffff,
      })
      left += BigInt(u.value)
    }
    for (const o of outputs) {
      check(
        Number.isSafeInteger(o.value) && o.value >= networks[coin].dust,
        'Output below minimum',
      )
      tx.addOutput({ script: hex.decode(o.script), amount: BigInt(o.value) })
      left -= BigInt(o.value)
    }
    check(
      left >= 0n && left <= BigInt(networks[coin].fee * 20),
      'Invalid network fee',
    )
    for (const [i, u] of inputs.entries()) {
      const k = key(u.index),
        script = hex.decode(u.script)
      const hash =
        coin === 'bch'
          ? tx.preimageWitnessV0(i, script, 0x41, BigInt(u.value))
          : tx.preimageLegacy(i, script, 1)
      const sig = signECDSA(hash, k.privateKey)
      check(secp256k1.verify(sig, hash, k.publicKey), 'Signature failed')
      tx.updateInput(
        i,
        {
          finalScriptSig: Script.encode([
            Uint8Array.of(...sig, coin === 'bch' ? 65 : 1),
            k.publicKey,
          ]),
        },
        true,
      )
    }
    return { id: tx.id, raw: tx.hex, fee: Number(left) }
  }
  return { path, output, spend }
}
export function payment(
  wallet,
  coin,
  utxos,
  destination,
  value,
  changeIndex = 0,
) {
  const { dust, fee } = networks[coin]
  check(Number.isSafeInteger(value) && value >= dust, 'Amount below minimum')
  const selected = []
  let total = 0
  for (const u of [...utxos].sort((a, b) => b.value - a.value)) {
    if (u.confirmations < 1 || u.held) continue
    selected.push(u)
    total += u.value
    if (total >= value + fee) break
  }
  check(total >= value + fee, 'Insufficient confirmed funds including the fee')
  const change = total - value - fee
  const outputs = [{ script: destination, value }]
  if (change >= dust)
    outputs.push({ script: wallet.output(changeIndex), value: change })
  return { inputs: selected, outputs, ...wallet.spend(selected, outputs) }
}
export function decode(raw) {
  const tx = Transaction.fromRaw(hex.decode(raw))
  return {
    id: tx.id,
    lock: tx.lockTime,
    inputs: Array.from({ length: tx.inputsLength }, (_, i) => {
      const u = tx.getInput(i)
      return { txid: hex.encode(u.txid), vout: u.index, sequence: u.sequence }
    }),
    outputs: Array.from({ length: tx.outputsLength }, (_, i) => {
      const o = tx.getOutput(i)
      const value = Number(o.amount)
      check(Number.isSafeInteger(value))
      return { script: hex.encode(o.script), value }
    }),
  }
}

// Keep the payout private until a matching PSI lock is visible. The return
// spends the very same output and is valid only at a later block height.
export function spendable(coin, utxos) {
  return Math.max(
    0,
    ...utxos
      .filter((x) => !x.held && x.confirmations >= 1)
      .map((x) => x.value - networks[coin].fee),
  )
}
export function pairSpends(w, coin, snap, buyer, amount) {
  const { fee, dust } = networks[coin]
  check(
    Number.isSafeInteger(amount) &&
      amount >= dust &&
      /^76a914[0-9a-f]{40}88ac$/.test(buyer),
  )
  const input = snap.utxos.find(
    (u) =>
      !u.held &&
      u.confirmations >= 1 &&
      (u.value === amount + fee || u.value >= amount + fee + dust),
  )
  check(input, 'No single confirmed output covers this trade and change')
  const self = w.output(input.index),
    outputs = [{ script: buyer, value: amount }]
  if (input.value > amount + fee)
    outputs.push({ script: self, value: input.value - amount - fee })
  const pay = w.spend([input], outputs)
  const locktime = snap.headers[0].height + 6
  const recovery = w.spend(
    [input],
    [{ script: self, value: input.value - fee }],
    locktime,
  )
  return {
    raw: pay.raw,
    offer: {
      coin,
      payment: pay.id,
      refund: recovery.raw,
      locktime,
      buyer,
      anchor: input.txid + ':' + input.vout,
      value: input.value,
      script: self,
    },
  }
}
export function verifyReturn(o, coin) {
  const tx = Transaction.fromRaw(hex.decode(o.refund))
  const input = tx.getInput(0),
    script = hex.decode(o.script),
    output = tx.getOutput(0)
  check(
    o.coin === coin &&
      tx.inputsLength === 1 &&
      tx.outputsLength === 1 &&
      tx.version === 2 &&
      tx.lockTime === o.locktime &&
      tx.lockTime > 0 &&
      tx.lockTime < 500000000 &&
      input.sequence === 0xfffffffe &&
      hex.encode(input.txid) + ':' + input.index === o.anchor &&
      output.amount === BigInt(o.value - networks[coin].fee) &&
      hex.encode(output.script) === o.script,
    'Recovery terms changed',
  )
  const pieces = Script.decode(input.finalScriptSig)
  const [sig, key] = pieces
  const flag = coin === 'bch' ? 65 : 1
  check(
    pieces.length === 2 &&
      sig.at(-1) === flag &&
      hex.encode(p2pkh(key).script) === o.script,
  )
  const digest =
    coin === 'bch'
      ? tx.preimageWitnessV0(0, script, flag, BigInt(o.value))
      : tx.preimageLegacy(0, script, flag)
  check(
    secp256k1.verify(sig.slice(0, -1), digest, key),
    'Invalid recovery signature',
  )
  return tx.id
}
