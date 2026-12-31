import assert from 'node:assert/strict'
import { registerHooks } from 'node:module'
import test from 'node:test'
import { LAUNCHER_LANGUAGES, setLanguage, t } from '../src/i18n.ts'
import { frameGenProvider, launchHook, runtimePlan, vendor, warnNeuralRendering } from '../src/runtimePlan.ts'

registerHooks({
  resolve(specifier, context, next) {
    return next(/^(\.\/locales\/|\.\/(controls|ui|i18n|mod-art|mod-store|markdown)$)/.test(specifier) ? specifier + '.ts' : specifier, context)
  },
})
const { checkKey, packageKey, packageUpdates, pendingUpdates, renderMods } = await import('../src/mods.ts')
const { renderResults, searchMods } = await import('../src/mod-store.ts')
const { markdown } = await import('../src/markdown.ts')
const { modArt } = await import('../src/mod-art.ts')
const { esc } = await import('../src/ui.ts')

function fixture() {
  return {
    folders: [{ path: 'mods', default: true }, { path: 'other', fromEnv: true }],
    mods: [
      { name: '<x>&.asi', enabled: true, path: 'mods/<x>&.asi', folder: 'mods', shadowed: true },
      { name: 'a.dll', enabled: true, path: 'other/a.dll', folder: 'other', conflict: true },
    ],
    warnings: ['<script>bad()</script>'],
    noMods: true,
    vise: { enabled: true, canToggle: false, pluginsDir: 'plugins', scriptsDir: 'scripts', watch: false,
      plugins: [{ name: 'vise-luau.asi', enabled: false }], scripts: [{ name: 'one.luau', enabled: true }] },
  }
}
const inputs = html => html.match(/<input[^>]*>/g) ?? []

test('a tile shows its update, its site and its details button outside the switch label', () => {
  const list = fixture()
  const path = list.mods[0].path
  const source = { repo: 'addons/test', version: '1.0' }
  const options = result => ({ checks: new Map([[checkKey(source), result]]) })
  const update = options({ available: true, source, tag: '<v2>' })
  list.updates = { [path]: source }
  list.origins = { [path]: { from: 'github.com', page: true, added: 0, previous: null } }
  list.mods[0].shadowed = false
  list.noMods = false
  const html = renderMods(list, '', false, false, update)
  assert.match(html, /data-action="mods-update"/)
  assert.match(html, /Update to &lt;v2&gt;/)
  assert.doesNotMatch(html, /<v2>|mods-update-all/)
  assert.match(html, /<bdi>GitHub<\/bdi>/)
  assert.equal(html.match(/<bdi>Unknown<\/bdi>/g).length, 3, 'files with no record do not claim a site')
  assert.equal(html.match(/data-action="mods-details"/g).length, 1)
  assert.match(html, /data-path="mods\/&lt;x&gt;&amp;\.asi"/)
  for (const label of html.match(/<label\b.*?<\/label>/gs)) assert.doesNotMatch(label, /data-action="mods-/)
  const busy = renderMods(list, '', false, true, { ...update, progress: 'Updating…' })
  assert.match(busy, /role="status">Updating…/)
  for (const action of ['update', 'details', 'add']) {
    assert.match(busy, new RegExp('data-action="mods-' + action + '"[^>]*disabled'))
  }
  const failed = renderMods(list, '', false, false, options('<error>'))
  assert.match(failed, /Check failed · &lt;error&gt;/)
  assert.doesNotMatch(failed, /data-action="mods-update"/)
  const current = renderMods(list, '', false, false, options({ available: false }))
  assert.match(current, /Up to date/)
  assert.doesNotMatch(current, /data-action="mods-update"/)
  const unknown = renderMods(list, '', false, false, options({ available: null, tag: 'v2.0' }))
  assert.match(unknown, /Latest release: v2.0/)
  assert.doesNotMatch(unknown, /data-action="mods-update"|Up to date/)
  list.updates[path] = { ...source, version: '2.0' }
  assert.doesNotMatch(renderMods(list, '', false, false, update), /data-action="mods-update"|Up to date/)
})

test('switching a mod off keeps its known update, and two or more can be updated together', () => {
  const list = fixture()
  const source = { repo: 'a/b', version: 'v1' }
  const checks = new Map([[checkKey(source), { source, tag: 'v2', available: true }]])
  list.updates = { [list.mods[0].path]: source }
  assert.deepEqual(pendingUpdates(list, checks), ['mods/<x>&.asi'])
  list.mods[0].path += '.disabled'
  list.updates = { [list.mods[0].path]: source, [list.mods[1].path]: source }
  assert.equal(pendingUpdates(list, checks).length, 2)
  assert.match(renderMods(list, '', false, false, { checks }), /data-action="mods-update-all"[^>]*>.*Update 2 mods/s)
  assert.deepEqual(pendingUpdates(undefined, checks), [])
})

const listing = (id, more = {}) => ({
  id, name: id, author: 'someone', about: '', kind: 'gameplay', site: 'aviary', sites: ['aviary'], page: 'https://example.com', repo: 'owner/' + id,
  version: '1.0', updated: '2026-12-20', listed: '2026-12-01', stars: 0, downloads: 0, images: [], needs: [], keys: [],
  tested: { yes: 0, all: 0 }, ready: true, size: 0, ...more,
})
const shop = (mods, more = {}) => ({
  catalog: { mods, sites: [{ id: 'aviary', count: mods.length, at: 1, error: null }, { id: 'portwatch', count: 0, at: 0, error: 'The mod\'s site does not answer.' }] },
  loading: false, query: '', kind: '', source: '', look: 'shelves', sort: 'popular', shown: 48, wall: false, jobs: new Map(), ...more,
})
const context = { jobs: new Map(), busy: false, updates: new Set() }
const pack = (id, more = {}) => ({
  id, name: id, from: 'github.com', page: true, repo: 'owner/' + id, version: '1.0', added: 0, previous: null, image: null,
  files: [], parts: [], needs: [], usedBy: [], listed: true, ...more,
})

test('Browse shows shelves, each site with its state, and one button that fits the mod', () => {
  const mods = [listing('Rain', { downloads: 900 }), listing('Boats', { downloads: 800 }), listing('Radio', { ready: false, downloads: 700 }), listing('Owned', { downloads: 600 })]
  const list = { ...fixture(), packages: [pack('Owned')] }
  const html = renderMods(list, '', false, false, { view: 'browse', store: shop(mods) })
  assert.match(html, /id="mods-view-browse"[^>]*aria-pressed="true"/)
  assert.match(html, /id="shelf-popular"/)
  assert.match(html, /aVIary: 4/)
  assert.match(html, /PortWatch: Check failed · The mod&#39;s site does not answer\./)
  assert.match(html, /data-action="mods-get" data-id="Rain"/)
  assert.match(html, /data-action="mods-visit" data-id="Radio"/)
  assert.doesNotMatch(html, /data-action="mods-get" data-id="(Radio|Owned)"/)
  assert.match(html, /You have this/)
  const empty = renderMods(list, '', false, false, { view: 'browse', store: shop([]) })
  assert.match(empty, /No mod list could be read/)
  assert.match(empty, /id="mods-relist"/)
})

test('text from a list cannot add markup or a script address to the page', () => {
  const bad = '"><img src=x onerror=alert(1)>'
  const mods = [listing(bad, { name: bad, about: bad, author: bad, version: bad, needs: [bad], keys: [bad], images: ['https://example.com/a.png' + bad, bad] })]
  for (const html of [
    renderMods(fixture(), '', false, false, { view: 'browse', store: shop(mods) }),
    renderMods(fixture(), '', false, false, { view: 'browse', store: shop(mods, { wall: true }) }),
    renderMods(fixture(), '', false, false, { view: 'browse', store: shop(mods, { open: bad, text: { about: bad, usage: bad, changes: bad } }) }),
    renderMods({ ...fixture(), packages: [pack(bad, { image: bad, needs: [{ id: bad, name: bad, ready: true }] })], clashes: [{ key: bad, mods: [bad] }],
      known: { 'mods/<x>&.asi': { id: bad, name: bad, version: bad } } }, '', false, false),
  ]) assert.doesNotMatch(html.replace(/"[^"]*"/g, '""'), /<img src=x|<[^>]* onerror=/)
})

test('author text keeps its shape and loses HTML, pictures and links', () => {
  const html = markdown('# Title\n\nSome **bold** `code` [here](javascript:alert(1)) ![p](https://x/y.png)\n- one\n- [x] two\n\n<script>alert(1)</script>\n```\n<b>raw</b>\n```')
  assert.match(html, /<h4>Title<\/h4>/)
  assert.match(html, /<strong>bold<\/strong> <code>code<\/code> here/)
  assert.match(html, /<ul><li>one<\/li><li>two<\/li><\/ul>/)
  assert.doesNotMatch(html, /<script|<a |<img|javascript:|<b>/)
  assert.doesNotMatch(markdown('<scr<b>ipt>alert(1)</scr</b>ipt> <img src=x\nonerror=y>'), /<(script|img|b)/)
  assert.equal(markdown(''), '')
})

test('search needs every word, finds authors and types, and puts matching names first', () => {
  const mods = [
    listing('Street Lights', { about: 'cars at night', downloads: 9000 }), listing('Car Sleep', { downloads: 5 }),
    listing('Radio', { author: 'Carla', kind: 'audio', downloads: 50 }), listing('Few', { tested: { yes: 1, all: 1 } }), listing('Many', { tested: { yes: 50, all: 51 } }),
    listing('Late', { listed: '2026-12-30' }),
  ]
  const names = (query, kind = '', sort = 'popular') => searchMods(mods, { query, kind, sort }).map(mod => mod.name)
  assert.deepEqual(names('car'), ['Car Sleep', 'Street Lights', 'Radio'])
  assert.deepEqual(names('NIGHT cars'), ['Street Lights'])
  assert.deepEqual(names('sound'), ['Radio'])
  assert.deepEqual(names('', 'audio'), ['Radio'])
  assert.equal(names('', '', 'tested')[0], 'Many')
  assert.equal(names('', '', 'new')[0], 'Late')
  assert.deepEqual(names('nothing like it'), [])
  assert.match(renderResults(shop(mods, { query: 'zzz' }), context), /No mods match your search/)
  const wall = renderResults(shop(mods, { wall: true, shown: 2 }), context)
  assert.equal(wall.match(/class="mod-card"/g).length, 2)
  assert.match(wall, /id="mods-more"/)
})

test('one site can be searched alone, also for mods that several sites list', () => {
  const mods = [listing('Rain', { sites: ['aviary', 'portwatch'] }), listing('Boats'), listing('Radio', { site: 'github', sites: ['github'] })]
  const names = source => searchMods(mods, { query: '', kind: '', sort: 'name', source }).map(mod => mod.name)
  assert.deepEqual(names('portwatch'), ['Rain'])
  assert.deepEqual(names('aviary'), ['Boats', 'Rain'])
  assert.deepEqual(names(''), ['Boats', 'Radio', 'Rain'])
  const html = renderMods(fixture(), '', false, false, { view: 'browse', store: shop(mods, { source: 'aviary', look: 'list' }) })
  assert.match(html, /<option value="aviary" selected>aVIary \(3\)<\/option>/)
  assert.match(html, /<option value="">All sources<\/option>/)
  assert.doesNotMatch(renderResults(shop(mods, { source: 'aviary', look: 'list' }), context), /data-id="Radio"/)
  const chosen = renderResults(shop(mods, { source: 'portwatch', look: 'list' }), context)
  assert.match(chosen, /<bdi>PortWatch<\/bdi>/)
  assert.doesNotMatch(chosen, /<bdi>aVIary<\/bdi>/)
  assert.match(renderResults(shop(mods, { source: 'gone' }), context), /No mods match your search.*id="mods-reset"/s)
})

test('each view shows the same mods, and a search leaves the shelves', () => {
  const mods = ['Rain', 'Boats', 'Radio', 'Cars'].map(name => listing(name))
  const pressed = more => renderMods(fixture(), '', false, false, { view: 'browse', store: shop(mods, more) }).match(/id="mods-look-(\w+)"[^>]*aria-pressed="true"/g)
  for (const look of ['large', 'grid', 'list']) {
    const html = renderResults(shop(mods, { look }), context)
    assert.match(html, new RegExp('class="mod-tiles is-' + look + '"'))
    assert.equal(html.match(/class="mod-card"/g).length, 4)
    assert.doesNotMatch(html, /mods-reset/, 'nothing to clear')
    assert.match(renderResults(shop(mods, { look, query: 'rain' }), context), new RegExp('is-' + look + '.*data-id="Rain"', 's'))
    assert.equal(pressed({ look }).length, 1)
  }
  assert.match(renderResults(shop(mods), context), /class="mod-shelf"/)
  assert.match(pressed({})[0], /shelves/)
  assert.match(renderResults(shop(mods, { query: 'rain' }), context), /is-grid/)
  assert.match(pressed({ query: 'rain' })[0], /look-grid/)
})

test('a mod page never claims that a mod works with Cider', () => {
  const mods = [listing('Rain', { site: 'portwatch', sites: ['portwatch', 'github'], tested: { yes: 4, all: 5 } }), listing('Boats')]
  const page = open => renderMods(fixture(), '', false, false, { view: 'browse', store: shop(mods, { open, text: { about: 'Hello', usage: '', changes: '' } }) })
  assert.match(page('Rain'), /4 of 5 testers say it works/)
  assert.match(page('Rain'), /Listed on<\/dt><dd><bdi>PortWatch, GitHub/)
  assert.match(page('Rain'), /Works with Cider<\/dt><dd><bdi>Unknown/)
  assert.match(page('Boats'), /Tested by players<\/dt><dd><bdi>Unknown/)
  assert.doesNotMatch(page('Boats'), /How to use it|What changed/)
  // A mod that left the lists meanwhile shows the shelves instead of an empty page.
  assert.match(page('Gone'), /id="mod-results"/)
})

test('a whole mod is one tile that hides its own files and offers what is missing', () => {
  const list = fixture()
  list.noMods = false
  list.mods = [{ name: 'boats.asi', path: 'mods/boats.asi', folder: 'mods', enabled: true }, { name: 'boats2.dll', path: 'mods/boats2.dll', folder: 'mods', enabled: false }]
  list.packages = [pack('Boats', { files: ['mods/boats.asi', 'mods/boats2.dll'] }), pack('Look', { needs: [{ id: 'vise', name: 'VISE', ready: true }] })]
  const checks = new Map([[packageKey(list.packages[0]), { source: {}, tag: '1.1', available: true }]])
  const html = renderMods(list, '', false, false, { checks })
  assert.deepEqual(packageUpdates(list, checks), ['Boats'])
  assert.match(html, /Mods on: 1 of 1/)
  assert.doesNotMatch(html, />boats2?</)
  assert.match(html, /Update to 1\.1/)
  assert.match(html, /Needs VISE/)
  assert.match(html, /data-id="vise" data-job="vise"/)
  const change = html.match(/data-mod="([^"]+)"[^>]*aria-label="Boats"|aria-label="Boats"[^>]*data-mod="([^"]+)"/)
  assert.deepEqual(JSON.parse(decodeURIComponent(change[1] ?? change[2])), { kind: 'package', id: 'Boats' })
  const loading = renderMods(list, '', false, false, { checks, store: shop([], { jobs: new Map([['Boats', '40 %']]) }) })
  assert.match(loading, /40 %/)
  assert.doesNotMatch(loading, /Update to 1\.1/)
})

test('a file added by hand says what it looks like and offers updates', () => {
  const list = fixture()
  list.mods[0].shadowed = false
  list.noMods = false
  list.known = { [list.mods[0].path]: { id: 'rain', name: 'Rain', version: '1.2' } }
  const html = renderMods(list, '', false, false)
  assert.match(html, /Looks like Rain 1\.2/)
  assert.match(html, /data-action="mods-adopt"/)
})

test('the crash search locks every switch and says what is on', () => {
  const list = { ...fixture(), noMods: false, clashes: [{ key: 'F5', mods: ['Rain', 'Boats'] }] }
  assert.match(renderMods(list, '', false, false), /<kbd>F5<\/kbd> <bdi>Rain, Boats/)
  const hunt = { state: 'try', mods: ['Rain'], fixed: ['ViceHook'], total: 4, left: 2, tries: 1 }
  const html = renderMods({ ...list, hunt }, '', false, false)
  assert.match(html, /Try 2: play the game now/)
  assert.match(html, /<bdi>ViceHook<\/bdi>/)
  assert.ok(inputs(html).every(input => input.includes(' disabled')))
  assert.doesNotMatch(html, /mods-hunt-start|id="mods-hunt-crashed"[^>]*disabled/)
  assert.match(renderMods({ ...list, hunt: { ...hunt, state: 'found' } }, '', false, false), /id="mods-hunt-keep"/)
  assert.match(renderMods({ ...list, hunt: { ...hunt, state: 'neither', mods: [] } }, '', false, false), /Your mods are not the cause/)
  assert.match(renderMods({ ...list, hunt }, '', false, true), /id="mods-hunt-crashed"[^>]*disabled/)
})

test('a drawn picture depends on the name alone and never contains it', () => {
  assert.equal(modArt('Rain.asi'), modArt('rain.ASI'))
  assert.notEqual(modArt('Rain.asi'), modArt('Roads.asi'))
  for (let i = 0; i < 300; i++) assert.doesNotMatch(modArt('"><x' + i), /NaN|undefined|><x/)
})

test('blocked and unreachable repositories do not hide independent results in any locale', async () => {
  globalThis.document = { documentElement: {} }
  const list = fixture()
  const errors = ['The site may not show this for legal reasons (HTTP 451).', 'The mod\'s site does not answer.']
  const results = [...errors, { available: true, tag: 'v2' }, { available: null, tag: 'rolling' }]
  const checks = new Map()
  list.updates = {}
  list.mods = results.map((result, i) => {
    const path = 'mods/' + i + '.asi'
    const source = { repo: 'owner/mod' + i, version: '1.0' }
    list.updates[path] = source
    checks.set(checkKey(source), typeof result === 'string' ? result : { ...result, source })
    return { name: i + '.asi', path, folder: 'mods', enabled: true }
  })
  for (const [language] of LAUNCHER_LANGUAGES.slice(1)) {
    await setLanguage(language)
    const html = renderMods(list, '', false, false, { checks })
    assert.equal(html.match(/class="mod-failure"/g).length, 2)
    assert.match(html, /451/)
    for (const error of errors) {
      if (language !== 'en') assert.notEqual(t(error), error)
      assert.ok(html.includes(esc(t(error))))
    }
    assert.ok(html.includes(t('Update to {0}', 'v2')))
    assert.ok(html.includes(t('Latest release: {0}', 'rolling')))
    assert.doesNotMatch(html, /class="mod-current"|mods-install/)
  }
  await setLanguage('en')
})

test('update checks isolate failures, ask once per version and discard late replies', async () => {
  const { runInNewContext } = await import('node:vm')
  const { launcherScript, statements } = await import('./launcher-source.mjs')
  const handler = statements.find(node => node.name?.text === 'checkUpdates' &&
    node.getSourceFile().fileName === 'pages/mods.ts')
  const sources = Object.fromEntries(['blocked', 'offline', 'new', 'unknown'].map(path =>
    [path, { repo: 'owner/' + path, version: '1' }]))
  const checks = new Map()
  let calls = 0
  const app = {
    mods: { updates: { ...sources, local: null } }, config: {}, checks, progress: '', modsRequest: 1, structuredClone, t, checkKey,
    updateModsBadge() {},
    async invoke(command, { path }) {
      assert.equal(command, 'check_mod_update')
      calls++
      if (path === 'blocked') throw 'The site may not show this for legal reasons (HTTP 451).'
      if (path === 'offline') throw 'The mod\'s site does not answer.'
      return { source: sources[path], tag: 'v2', available: path === 'new' ? true : null }
    },
  }
  const result = path => checks.get(checkKey(sources[path]))
  runInNewContext(launcherScript(handler.getText()), app)
  await app.checkUpdates()
  assert.match(result('blocked'), /451/)
  assert.match(result('offline'), /site does not answer/)
  assert.equal(result('new').available, true)
  assert.equal(result('unknown').available, null)
  await app.checkUpdates()
  assert.equal(calls, 4)
  checks.clear()
  const pending = app.checkUpdates()
  ++app.modsRequest
  await pending
  assert.equal(checks.size, 0)
})

test('one mod that cannot be updated leaves the others to go on', async () => {
  const { runInNewContext } = await import('node:vm')
  const { launcherScript, statements } = await import('./launcher-source.mjs')
  const handler = statements.find(node => node.name?.text === 'updateMods')
  const source = name => ({ repo: 'owner/' + name, version: 'v1' })
  const checks = new Map()
  const app = {
    mods: { updates: { bad: source('bad'), good: source('good') } }, config: {}, checks, progress: '', t, checkKey,
    setNotice() { assert.fail('a failure must not be reported as done') },
    async invoke(command, { path }) {
      assert.equal(command, 'update_mod')
      if (path === 'bad') throw 'The download is damaged. Try again.'
      return 'v2'
    },
  }
  runInNewContext(launcherScript(handler.getText()), app)
  await assert.rejects(app.updateMods(['bad', 'good']), error => error === 'The download is damaged. Try again.')
  assert.equal(checks.get(checkKey({ repo: 'owner/good', version: 'v2' })).available, false)
})

test('Mods safely renders every language and keeps file actions tied to their original paths', async () => {
  globalThis.document = { documentElement: {} }
  for (const [language] of LAUNCHER_LANGUAGES.slice(1)) {
    await setLanguage(language)
    const html = renderMods(fixture(), 'other', false, false)
    assert.ok(html.includes(t('Native mods')))
    assert.ok(html.includes(t('Inactive')))
    assert.ok(html.includes(t('Live reload is off.')))
    assert.ok(html.includes('LARP_NO_MODS=1'))
    assert.doesNotMatch(html, /<x>|<script>/)
    assert.match(html, /&lt;x&gt;&amp;\.asi/)
    const switches = inputs(html)
    assert.equal(switches.length, 6)
    assert.deepEqual(switches.map(s => s.includes(' disabled')), [true, false, true, true, false, false])
    const key = switches[1].match(/data-mod="([^"]+)"/)[1]
    assert.deepEqual(JSON.parse(decodeURIComponent(key)), { kind: 'file', path: 'mods/<x>&.asi' })
  }
  await setLanguage('en')
})

test('the active headline excludes shadowed duplicates and conflicting native mods', () => {
  const list = fixture()
  list.noMods = false
  list.mods.push({ name: '<x>&.asi', enabled: true, path: 'other/<x>&.asi', folder: 'other' })
  const html = renderMods(list, 'other', false, false)
  assert.match(html, /<h1[^>]*>My mods<\/h1>/)
  assert.match(html, /Mods on: 1 of 3/)
  assert.match(html, /Duplicate name/)
})

test('busy state prevents changes but leaves browsing and refresh available', () => {
  const list = fixture()
  const html = renderMods(list, 'other', false, true)
  assert.ok(inputs(html).every(input => input.includes(' disabled')))
  for (const kind of ['default', 'extra', 'plugins', 'scripts']) assert.ok(html.includes('id="mods-open-' + kind + '"'))
  assert.match(html, /data-action="mods-clear" disabled/)
  assert.match(html, /data-action="mods-browse" disabled/)
  assert.match(html, /data-action="mods-refresh">/)
  assert.match(renderMods({ ...list, vise: null, mods: [] }, '', false, false), /No native mods found/)
})

test('the mod profile list escapes names, marks the active one and respects locks', () => {
  const profiles = { active: 'Free "Roam" <x>', saved: ['Default', 'Patrol'], pending: false }
  const html = renderMods({ ...fixture(), profiles }, '', false, false)
  assert.equal((html.match(/<option[^>]* selected/g) ?? []).length, 1)
  assert.ok(html.indexOf('>Default<') < html.indexOf('>Patrol<'))
  assert.match(html, /value="Free &quot;Roam&quot; &lt;x&gt;" dir="auto" selected/)
  assert.match(html, /<option value="">New profile<\/option>/)
  assert.doesNotMatch(html, /<x>/)
  assert.match(html, /data-action="mods-rename"/)
  assert.match(html, /data-action="mods-delete"/)
  const busy = renderMods({ ...fixture(), profiles }, '', false, true)
  assert.match(busy, /<select id="mod-profile"[^>]*disabled/)
  const buttons = busy.match(/<button[^>]*data-action="mods-(?:rename|delete)"[^>]*>/g)
  assert.equal(buttons.length, 2)
  assert.ok(buttons.every(b => b.includes('disabled')))
  const empty = renderMods({ ...fixture(), mods: [] }, '', false, false)
  assert.doesNotMatch(empty, /mods-delete|mods-rename/)
})

const packages = ['agility', 'sdl', 'dlss', 'dlss-int8', 'dlss-rr', 'dlss-latewarp', 'streamline', 'mfg', 'fsr', 'xess']
  .map(id => ({ id, status: 'Verified' }))
const settings = { upscaler: 'default', generator: 'default', generation: 'off', int8: false, rr: 'off', unlocker: false, frameWarp: 'off' }
test('only recommend packages needed by the selected GPU and features', () => {
  const plan = (vendorId, overrides, arch) => runtimePlan(packages, { vendorId, arch }, { ...settings, ...overrides }).recommended.map(p => p.id)
  assert.deepEqual(plan(0x1002), ['agility', 'sdl', 'fsr'])
  assert.deepEqual(plan(0x1002, { upscaler: 'dlss', generator: 'dlss', generation: '2x', unlocker: true, frameWarp: 'on' }), ['agility', 'sdl', 'fsr'])
  assert.deepEqual(plan(0x8086, { upscaler: 'xess' }), ['agility', 'sdl', 'xess'])
  assert.deepEqual(plan(0x10de, { upscaler: 'off' }), ['agility', 'sdl'])
  assert.deepEqual(plan(0x10de, { rr: 'on', int8: true, frameWarp: 'on', generation: '3x', unlocker: true }, 'ada'),
    ['agility', 'sdl', 'dlss', 'dlss-int8', 'dlss-rr', 'dlss-latewarp', 'streamline', 'mfg'])
  assert.equal(vendor({ vendorId: 0x1002, gpu: 'NVIDIA' }), 'amd')
  assert.equal(vendor({ gpu: 'Intel Arc' }), 'intel')
  assert.equal(vendor(), 'unknown')
})
test('DLSS providers and openNR warnings track the selected generation path, including Auto', () => {
  for (const [arch, int8, two, multi] of [
    ['ada', false, 'native', 'unlocker'], ['rtx40', true, 'native', 'unlocker'],
    ['blackwell', false, 'native', 'native'], ['rtx50', true, 'native', 'native'],
    ['turing', false, 'unlocker', 'unlocker'], ['rtx20', true, 'int8', 'int8'],
    ['ampere', true, 'int8', 'int8'], ['rtx30', false, 'unlocker', 'unlocker'],
    ['rdna3', true, 'none', 'none'], ['unknown', false, 'none', 'none'], [undefined, true, 'none', 'none'],
  ]) {
    for (const generator of ['default', 'dlss', 'fsr', 'xess']) {
      for (const multiplier of ['off', 'default', '2x', '3x', '4x']) {
        const dlss = ['default', 'dlss'].includes(generator)
        const expected = !dlss || ['off', 'default'].includes(multiplier) ? 'none' : multiplier === '2x' ? two : multi
        const provider = frameGenProvider(arch, int8, multiplier, generator)
        const label = [arch, int8, multiplier, generator].join('/')
        assert.equal(provider, expected, label)
        for (const unlocker of [true, false]) {
          assert.equal(warnNeuralRendering(false, provider, multiplier, unlocker), false, label)
          const warning = expected === 'unlocker' && (unlocker || multiplier === '3x' || multiplier === '4x')
          assert.equal(warnNeuralRendering(true, provider, multiplier, unlocker), warning, label)
        }
      }
    }
  }
})

// The same table as dlss_fg_runtime in the launcher backend.
test('RTX 20/30 load the unlocker only for active DLSS, while INT8 stays available', () => {
  for (const arch of ['turing', 'rtx20', 'ampere', 'rtx30', 'ada', 'rtx40', 'blackwell', 'rtx50', 'rdna3', undefined]) {
    const older = ['turing', 'rtx20', 'ampere', 'rtx30'].includes(arch)
    for (const generator of ['default', 'dlss', 'fsr', 'xess']) {
      for (const rate of ['off', 'default', '2x', '3x', '4x']) {
        const active = !['off', 'default'].includes(rate)
        const dlss = active && ['dlss', 'default'].includes(generator)
        const unlock = dlss && (older || (['ada', 'rtx40'].includes(arch) && rate !== '2x'))
        for (const int8 of [true, false]) {
          const expected = int8 && older && !(active && generator === 'xess') ? 'int8' : unlock ? 'unlocker' : 'none'
          assert.equal(launchHook(arch, int8, rate, generator), expected, [arch, generator, rate, int8].join('/'))
        }
      }
    }
  }
})

test('only the INT8 proxy needs standby packages', () => {
  const fg = ['streamline', 'mfg', 'dlss-int8', 'xess']
  const plan = (arch, overrides, vendorId = 0x10de) => runtimePlan(packages, { vendorId, arch },
    { ...settings, upscaler: 'fsr', unlocker: true, ...overrides }).recommended.map(pkg => pkg.id).filter(id => fg.includes(id))
  for (const arch of ['turing', 'ampere']) {
    for (const generation of ['off', 'default']) {
      assert.deepEqual(plan(arch, { generation }), [], generation)
      assert.deepEqual(plan(arch, { generation, unlocker: false }), [])
      assert.deepEqual(plan(arch, { generation, customUnlocker: true }), [])
      assert.deepEqual(plan(arch, { generation, neuralRendering: true }), [])
      for (const unlocker of [true, false]) {
        assert.deepEqual(plan(arch, { generation, int8: true, neuralRendering: true, unlocker }), ['dlss-int8', 'streamline'])
      }
    }
    assert.deepEqual(plan(arch, { generation: '2x', generator: 'fsr' }), [])
    assert.deepEqual(plan(arch, { generation: '2x', neuralRendering: true }), ['streamline', 'mfg'])
    // Streamline stays out of an XeSS run.
    assert.deepEqual(plan(arch, { generation: '2x', generator: 'xess' }), ['xess'])
  }
  for (const arch of ['ada', 'blackwell', 'unknown', undefined]) {
    assert.deepEqual(plan(arch, {}), [], arch)
    assert.deepEqual(plan(arch, { int8: true }), [], arch)
  }
  assert.deepEqual(plan('ampere', { int8: true }, 0x1002), [])
})

test('FG package recommendations ignore stale unlocker flags and include INT8 even with FSR upscaling', () => {
  for (const [arch, generation, int8, extra] of [
    ['ada', '2x', false, []], ['ada', '3x', false, ['mfg']], ['blackwell', '4x', false, []],
    ['ampere', '2x', true, ['dlss-int8']], ['turing', '2x', false, ['mfg']],
  ]) {
    const gpu = { arch, vendorId: 0x10de }
    const plan = runtimePlan(packages, gpu, { ...settings, upscaler: 'fsr', generation, int8, unlocker: true })
    assert.deepEqual(plan.recommended.map(pkg => pkg.id).filter(id => ['mfg', 'dlss-int8'].includes(id)), extra, arch)
  }
})

test('an installed package with a mismatched hash still needs repair', () => {
  const altered = packages.map(p => ({ ...p, status: p.id === 'fsr' ? 'Installed' : p.id === 'mfg' ? 'Missing' : p.status }))
  const plan = runtimePlan(altered, { vendorId: 0x1002 }, settings)
  assert.deepEqual(plan.pending.map(p => p.id), ['fsr'])
  assert.equal(plan.verified, 2)
})

test('DLSS frame generation alone does not install the DLSS upscaling package', () => {
  for (const upscaler of ['fsr', 'off', 'dlss', 'default']) {
    const plan = runtimePlan(packages, { arch: 'ada', vendorId: 0x10de },
      { ...settings, upscaler, generator: 'dlss', generation: '2x' })
    const ids = plan.recommended.map(pkg => pkg.id)
    assert.equal(ids.includes('streamline'), true)
    assert.equal(ids.includes('dlss'), ['dlss', 'default'].includes(upscaler))
  }
})

test('interrupted switches offer recovery instead of overwriting either profile', () => {
  const profiles = { active: 'Patrol', saved: ['Default'], pending: true }
  const html = renderMods({ ...fixture(), profiles }, '', true, false)
  assert.match(html, /data-action="mods-restore"/)
  assert.doesNotMatch(html, /data-action="mods-(delete|rename)"|id="mod-profile"/)
  const deleted = renderMods({ ...fixture(), profiles: { active: 'Default', saved: [] } }, '', false, false)
  assert.doesNotMatch(deleted, /Patrol|data-action="mods-delete"/)
})

test('a VISE package has a switch, whether Cider added it or the player did', () => {
  const list = fixture()
  const file = name => ({ name, enabled: true, path: `packages/${name}/vise.mod.json` })
  list.vise.packages = [file('shop'), file('byhand')]
  list.packages = [{ id: 'better-shop', name: 'Better shop', from: '', version: '1', needs: [], usedBy: [], parts: [], files: [file('shop').path] }]
  const changes = inputs(renderMods(list, '', false, false)).map(input => decodeURIComponent(input.match(/data-mod="([^"]*)"/)?.[1] ?? input))
  assert.equal(changes.filter(change => change.includes('"kind":"package","id":"better-shop"')).length, 1)
  assert.equal(changes.filter(change => change.includes('"kind":"folder"')).length, 1)
  assert.ok(changes.some(change => change.includes('"kind":"folder","name":"byhand"')))
})

test('author text keeps its key names, addresses and numbered steps', () => {
  const html = markdown('Press <F7>, <E> or <INSERT>. Edit `<key>` in <your folder>.<br>See <https://example.com/a>.\n\n1. First\n2. Second\n\n- point\n3) Third\n\n<b>loud</b> <h1 align="center">x</h1>')
  for (const text of ['&lt;F7&gt;', '&lt;E&gt;', '&lt;INSERT&gt;', '<code>&lt;key&gt;</code>', '&lt;your folder&gt;', 'See https://example.com/a.']) assert.ok(html.includes(text), text)
  assert.match(html, /<ol><li>First<\/li><li>Second<\/li><\/ol><ul><li>point<\/li><\/ul><ol start="3"><li>Third<\/li><\/ol>/)
  assert.match(html, /<p>loud x<\/p>/)
})

async function page(names, more) {
  const { createContext, runInContext } = await import('node:vm')
  const { launcherScript, statements } = await import('./launcher-source.mjs')
  const source = names.map(name => statements.find(node => node.getSourceFile().fileName === 'pages/mods.ts' &&
    (node.name?.text === name || node.declarationList?.declarations[0].name.text === name)).getText()).join('\n')
  const app = { t, tx: t, setTimeout, renderPane() {}, el: () => null, document: { activeElement: null }, tab: 'Mods', config: {}, ...more }
  createContext(app)
  runInContext(launcherScript(source), app)
  return app
}

test('leaving the search box does not draw the same mods again under the mouse', async () => {
  let drawn = 0
  const store = { query: '', kind: '', source: '', sort: 'popular', shown: 96 }
  const app = await page(['wireBrowse'], { store, PAGE: 48, drawResults() { drawn++ } })
  const host = { addEventListener() {}, querySelectorAll: () => [] }
  app.wireBrowse(host)
  host.oninput({ target: { id: 'mod-query', value: 'rain' } })
  assert.deepEqual([drawn, store.query, store.shown], [1, 'rain', 48])
  store.shown = 96
  host.onchange({ target: { id: 'mod-query', value: 'rain' } })
  assert.deepEqual([drawn, store.shown], [1, 96])
  host.onchange({ target: { id: 'mod-kind', value: 'maps' } })
  host.onchange({ target: { id: 'something-else', value: 'x' } })
  assert.deepEqual([drawn, store.kind], [2, 'maps'])
})

async function adding(more) {
  const calls = [], said = []
  const app = await page(['changeMods', 'finishAdding'], {
    modsBusy: false, modsRequest: 0, progress: '', askedFor: new Map(), mods: { packages: [{ id: 'rain' }] },
    agree: async () => ({ needs: false }), refreshMods: async () => {}, setNotice: text => said.push(text),
    modsLocked() { return app.modsBusy || !!app.playing }, invoke: async command => { calls.push(command) }, ...more,
  })
  return { app, calls, said, add: () => app.finishAdding({ id: 'rain', name: 'Rain', token: 1, installed: true, files: [], needs: [], left: [] }) }
}

test('an update that cannot be put in place is not called done', async () => {
  const { calls, said, add } = await adding({ playing: true })
  await add()
  assert.deepEqual(calls, ['cancel_mod'])
  assert.deepEqual(said, ['Mods can be changed once the current task is done.'])
})

test('nothing is downloaded or added until it is clear which Cider folder is in use', async () => {
  const { app, calls, add } = await adding({ coreMismatch: { selected: 'old', bundled: 'new' } })
  await assert.rejects(add, /^Error: Choose which Cider|Choose which Cider/)
  assert.deepEqual(calls, ['cancel_mod'])
  delete app.coreMismatch
  await add()
  assert.deepEqual(calls, ['cancel_mod', 'install_mod', 'cancel_mod'])

  const asked = []
  const get = await page(['getMod'], {
    jobs: new Map(), coreMismatch: { selected: 'old', bundled: 'new' }, modsLocked: () => false,
    setJob() {}, invoke: async command => { asked.push(command) },
  })
  await assert.rejects(() => get.getMod('rain'), /Choose which Cider/)
  assert.deepEqual(asked, [])
})

test('a new mod is not said to load while native mods are off', async () => {
  const added = async (off, noMods, mods) => {
    const { app, said } = await adding({
      config: { launch: { disableNativeMods: off } }, mods: { noMods, mods, packages: [{ id: 'rain', files: ['a.asi'] }] },
    })
    await app.finishAdding({ id: 'rain', name: 'Rain', token: 1, installed: false, files: [], needs: [], left: [] })
    return said[0]
  }
  const native = [{ path: 'a.asi' }]
  assert.match(await added(false, false, native), /loads the next time you play/)
  assert.match(await added(true, false, native), /Native mods are off/)
  assert.match(await added(false, true, native), /Native mods are off/)
  assert.match(await added(true, false, []), /loads the next time you play/, 'VISE loads its own plugins')
})

test('an update waits for the mod that is being added just now', async () => {
  const { app, calls, said, add } = await adding({ modsBusy: true })
  const done = add()
  await new Promise(resolve => setTimeout(resolve, 150))
  assert.deepEqual(calls, [])
  app.modsBusy = false
  await done
  assert.deepEqual(calls, ['install_mod', 'cancel_mod'])
  assert.match(said[0], /^Updated\./)
})

test('an update asks before it replaces a file the player changed', async () => {
  const asked = []
  const app = await page(['agree'], {
    esc, siteName: name => name, trusted: () => true, localStorage: { setItem() {} },
    confirmAction: async (...all) => { asked.push(all.join('\n')); return true },
  })
  const report = edited => ({ name: 'Rain', installed: true, scanned: true, from: '', left: [], needs: [], files: [{ name: 'scripts/a.luau', size: 1, replaces: true, edited }] })
  await app.agree(report(false), false)
  assert.equal(asked.length, 0)
  await app.agree(report(true), false)
  assert.match(asked[0], /Update · Rain[^]*a\.luau[^]*You changed this file\./)
})

test('a list that did not answer is asked again after minutes, not hours', async () => {
  for (const [error, wait] of [[null, 120], ['The mod\'s site does not answer.', 5]]) {
    const app = await page(['LISTS_LAST', 'ASK_AGAIN', 'loadCatalog'], {
      store: { catalog: {} }, view: 'browse', listed: 0, setNotice: assert.fail, invoke: async () => ({ mods: [], sites: [{ id: 'aviary', error }] }),
    })
    await app.loadCatalog()
    const minutes = (app.listed + 120 * 60_000 - Date.now()) / 60_000
    assert.ok(Math.abs(minutes - wait) < 0.1, `${minutes}`)
  }
})
