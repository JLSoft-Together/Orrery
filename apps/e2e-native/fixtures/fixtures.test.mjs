import assert from 'node:assert/strict'
import test from 'node:test'
import { createPhone, memoryPair, PhoneError } from './phone.mjs'
import { BOT, isLoopback, PAIRED, startFakeTelegram, STRANGER } from './telegram.mjs'

const api = (fake, method, body) =>
  fetch(`${fake.url}/bot${fake.token}/${method}`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body ?? {}) }).then((r) => r.json())

test('telegram: binds loopback ephemeral port, env var', async () => {
  const fake = await startFakeTelegram()
  try {
    assert.ok(fake.port > 0)
    assert.ok(isLoopback(fake.url))
    assert.equal(fake.env().CCM_TELEGRAM_URL_OVERRIDE, fake.url)
    assert.equal((await api(fake, 'getMe')).result.username, BOT.username)
  } finally {
    await fake.close()
  }
})

test('telegram: wrong token is 401', async () => {
  const fake = await startFakeTelegram({ token: 't1' })
  try {
    const r = await fetch(`${fake.url}/botbad/getMe`)
    assert.equal(r.status, 401)
  } finally {
    await fake.close()
  }
})

test('telegram: getUpdates returns queued, offset acks, empty poll returns []', async () => {
  const fake = await startFakeTelegram({ longPollMs: 50 })
  try {
    const u = fake.pairedMessage(`@${BOT.username} hello`)
    const a = await api(fake, 'getUpdates', { offset: 0 })
    assert.equal(a.result.length, 1)
    assert.equal(a.result[0].message.from.id, PAIRED.id)
    assert.equal(a.result[0].message.entities[0].type, 'mention')
    const b = await api(fake, 'getUpdates', { offset: u.update_id + 1 })
    assert.deepEqual(b.result, [])
    fake.strangerMessage('hi')
    const c = await api(fake, 'getUpdates', { offset: u.update_id + 1 })
    assert.equal(c.result[0].message.from.id, STRANGER.id)
  } finally {
    await fake.close()
  }
})

test('telegram: long poll wakes on new update', async () => {
  const fake = await startFakeTelegram({ longPollMs: 2000 })
  try {
    const p = api(fake, 'getUpdates', { offset: 0, timeout: 2 })
    setTimeout(() => fake.pairedMessage('late'), 50)
    const t0 = Date.now()
    const r = await p
    assert.equal(r.result.length, 1)
    assert.ok(Date.now() - t0 < 1500)
  } finally {
    await fake.close()
  }
})

test('telegram: sendMessage records buttons, callback query round trip', async () => {
  const fake = await startFakeTelegram({ longPollMs: 50 })
  try {
    await api(fake, 'sendMessage', { chat_id: PAIRED.id, text: 'pick', reply_markup: { inline_keyboard: [[{ text: 'A', callback_data: 'a' }, { text: 'B', callback_data: 'b' }]] } })
    const sent = await fake.waitSent((s) => s.text === 'pick')
    assert.deepEqual(sent.buttons.map((b) => b.callback_data), ['a', 'b'])
    const cb = fake.callback('b')
    const r = await api(fake, 'getUpdates', { offset: cb.update_id })
    assert.equal(r.result[0].callback_query.data, 'b')
    assert.equal(r.result[0].callback_query.message.message_id, sent.messageId)
    await api(fake, 'answerCallbackQuery', { callback_query_id: r.result[0].callback_query.id })
    assert.equal(fake.state.answered.length, 1)
    assert.equal(fake.sentTo(STRANGER.id).length, 0)
    assert.equal(await fake.waitSent((s) => s.text === 'none', 80), null)
  } finally {
    await fake.close()
  }
})

test('phone: hello, call/reply, events, errors, timeout', async () => {
  const phone = memoryPair({
    handle: (m) => {
      if (m.t === 'hello') return [{ re: m.id, ok: true, machine: 'm1', control: true }, { t: 'ws.snapshot', rev: 1, tabs: [] }]
      if (m.t === 'ws.send') return { re: m.id, ok: false, error: 'denied' }
      return undefined
    },
  })
  const hello = await phone.connect()
  assert.equal(hello.machine, 'm1')
  assert.equal(phone.rev, 1)
  assert.equal((await phone.waitType('ws.snapshot')).rev, 1)
  await assert.rejects(phone.send('k', 'x'), (e) => e instanceof PhoneError && e.code === 'denied')
  await assert.rejects(phone.call('noop', {}, 40), (e) => e.code === 'timeout')
  phone.receive({ t: 'ws.patch', base: 1, rev: 2, ops: [] })
  assert.equal(phone.rev, 2)
  const later = phone.waitType('push', 500)
  setTimeout(() => phone.receive({ t: 'push', choices: ['a'] }), 20)
  assert.deepEqual((await later).choices, ['a'])
  phone.close()
})

test('phone: requires transport, close rejects pending', async () => {
  assert.throws(() => createPhone({}), (e) => e.code === 'bad_args')
  const p = createPhone({ transport: { send() {}, close() {} } })
  const pending = p.call('x', {}, 5000)
  p.close()
  await assert.rejects(pending, (e) => e.code === 'closed')
})
