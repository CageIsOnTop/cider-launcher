import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import { launchFields, segmentedTitleControls } from '../src/controls.ts'
import { LAUNCHER_LANGUAGES, t } from '../src/i18n.ts'
import { settingCopy } from '../src/pages/settings/copy.ts'
import { launcherScript, statements } from './launcher-source.mjs'
registerHooks({
  resolve(specifier, context, next) {
    return next(specifier.startsWith('.') && !specifier.endsWith('.ts') && !specifier.endsWith('.mjs') ? specifier + '.ts' : specifier, context)
  },
})
const { groups } = await import('../src/pages/settings/sections.ts')
const { esc } = await import('../src/ui.ts')

const read = path => readFileSync(new URL(path, import.meta.url), 'utf8')
const names = ['codeValue', 'renderCodeChanges', 'showSettingsCode']
const languages = LAUNCHER_LANGUAGES.map(([code]) => code).filter(code => !['auto', 'en'].includes(code))
const settle = () => new Promise(resolve => setImmediate(resolve))

function fixture(invoke) {
  const functions = statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
  assert.equal(functions.length, names.length)
  const parts = {}
  const part = id => parts[id] ??= {
    id, value: '', disabled: id === 'code-add', className: '', innerHTML: '', textContent: '', focused: 0,
    focus() { this.focused++ }, select() {}, replaceChildren() { this.innerHTML = '' }, querySelector: () => part(id + '-text'),
  }
  const dialog = {
    setAttribute() {}, remove() { this.removed = true }, showModal() { this.shown = true }, returnValue: '',
    querySelector: selector => part(selector.slice(1)),
  }
  const app = {
    invoke, esc, t, tx: (...args) => esc(t(...args)), icons: {}, launchFields, segmentedTitleControls, settingCopy,
    formatChoiceLabel: value => value, config: { mine: true }, definitions: new Map([['tree_quality', { advanced: true, label: 'Trees' }]]),
    document: { createElement: () => dialog, body: { append() {} } }, navigator: { clipboard: { async writeText(text) { app.copied = text } } },
  }
  runInNewContext(launcherScript(functions.map(node => node.getText().replace(/^export /, '')).join('\n')), app)
  return { app, dialog, part }
}

test('the code box previews a pasted code and hands it over only when something would change', async () => {
  const answers = { good: { changes: [{ key: 'upscaler', from: 'fsr', to: 'dlss' }], newer: 0 }, same: { changes: [], newer: 0 } }
  const asked = []
  const { app, dialog, part } = fixture(async (command, args) => {
    asked.push(command)
    assert.equal(args.config.mine, true)
    if (command === 'settings_code') return 'CIDER1-MINE'
    if (!answers[args.code]) throw 'settings-code-broken'
    return answers[args.code]
  })
  const chosen = app.showSettingsCode(error => 'why: ' + error)
  await settle()
  assert.ok(dialog.shown && dialog.innerHTML.includes('CIDER1-MINE'))
  await part('code-copy').onclick()
  assert.equal(app.copied, 'CIDER1-MINE')

  const paste = async text => { part('code-theirs').value = text; await part('code-theirs').oninput() }
  await paste('bad')
  assert.equal(part('code-result').textContent, 'why: settings-code-broken')
  assert.equal(part('code-add').disabled, true)
  await paste('same')
  assert.equal(part('code-add').disabled, true)
  assert.match(part('code-result').innerHTML, /already use/)
  await paste('good')
  assert.equal(part('code-add').disabled, false)
  assert.match(part('code-result').innerHTML, /FSR.*DLSS/)
  const before = asked.length
  await paste('  ')
  assert.equal(part('code-add').disabled, true)
  assert.equal(asked.length, before)

  await paste('good')
  dialog.returnValue = 'add'
  dialog.onclose()
  assert.equal(await chosen, 'good')
  assert.ok(dialog.removed)
})

test('a slow answer for an earlier text never replaces a later one', async () => {
  const waits = {}
  const { app, part } = fixture((command, args) => command === 'settings_code' ? Promise.resolve('X')
    : new Promise((resolve, reject) => { waits[args.code] = { resolve, reject } }))
  void app.showSettingsCode(String)
  await settle()
  part('code-theirs').value = 'first'
  const first = part('code-theirs').oninput()
  part('code-theirs').value = 'second'
  const second = part('code-theirs').oninput()
  waits.second.reject('later')
  await second
  waits.first.resolve({ changes: [{ key: 'upscaler', from: 'fsr', to: 'dlss' }], newer: 0 })
  await first
  assert.equal(part('code-result').textContent, 'later')
  assert.equal(part('code-add').disabled, true)
})

test('a change is told in the words of its row, and nothing in it becomes markup', () => {
  const { app } = fixture(async () => '')
  const html = app.renderCodeChanges({ newer: 2, changes: [
    { key: 'console', from: 'series-s', to: 'series-x' }, { key: 'rainFix', from: 'on', to: 'off' },
    { key: 'tree_quality', from: 'default', to: 'high' }, { key: '<b>', from: '<i>', to: '&' },
  ] })
  for (const text of ['Console quality', 'Series X', '>Off<', 'Trees', '>Console<', 'newer Cider: 2', 'will change: 4']) assert.ok(html.includes(text), text)
  assert.ok(html.includes('&lt;b&gt;') && html.includes('&lt;i&gt;') && !html.includes('<i>'))
})

test('the code box and the background rows are translated in every locale', async () => {
  const keys = [...read('../src/settings-code.ts').matchAll(/\btx?\('([^']+)'/g)].map(match => match[1])
  keys.push('When you switch to another window')
  for (const key of ['background_fps', 'background_mute', 'sticky_keys_guard']) keys.push(settingCopy[key].label, settingCopy[key].description)
  for (const code of languages) {
    const catalog = (await import('../src/locales/' + code + '.ts')).default
    for (const key of keys) {
      assert.ok(catalog[key]?.trim(), code + ' missing ' + key)
      assert.equal(catalog[key].includes('{0}'), key.includes('{0}'), code + ' ' + key)
    }
  }
})

test('the three options are beside what they belong to, off or harmless by default, and on no profile', () => {
  assert.deepEqual(groups.display.find(([label]) => label === 'When you switch to another window')[1], ['background_fps', 'background_mute'])
  assert.ok(groups.controls.find(([label]) => label === 'Keyboard')[1].includes('sticky_keys_guard'))
  assert.deepEqual(segmentedTitleControls.background_fps.map(option => option.value), ['off', '15', '30', '60'])
  const f10 = read('../../crates/larp-hle/src/settings/menu/catalog.rs')
  for (const key of ['background_fps', 'background_mute', 'sticky_keys_guard']) {
    const [, label] = f10.match(new RegExp(`"${key}" => row\\("([^"]+)"`))
    assert.equal(label, settingCopy[key].label)
  }
})
