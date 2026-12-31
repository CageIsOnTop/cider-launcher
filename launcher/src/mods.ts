import { icons } from './controls'
import { t } from './i18n'
import { modArt } from './mod-art'
import { picture, renderBrowse, type Store } from './mod-store'
import { esc, renderSwitch } from './ui'

type ModFile = { name: string; path: string; enabled: boolean; conflict: boolean }
export type ModSource = { repo: string; version: string }
export type ModUpdate = { source: ModSource; tag: string; available: boolean | null }
// Kept by repository and version, so a mod that is switched off or renamed keeps its result.
export type ModChecks = Map<string, ModUpdate | string>
export const checkKey = (source: ModSource) => source.repo + '\n' + source.version
export type ModOrigin = { from: string; page: boolean; added: number; previous: string | null }
export type Need = { id: string; name: string; ready: boolean }
/** What adding a mod would do. */
export type ModReport = {
  token: number; id: string; name: string; version: string; from: string; scanned: boolean; installed: boolean
  files: { name: string; size: number; replaces: boolean; edited: boolean }[]; left: string[]; needs: Need[]
}
/** A mod that Cider added as a whole. */
export type ModPackage = {
  id: string; name: string; from: string; page: boolean; repo: string; version: string; added: number
  previous: string | null; image: string | null; files: string[]; parts: string[]; needs: Need[]; usedBy: string[]; listed: boolean
}
type Clash = { key: string; mods: string[] }
type Hunt = { state: 'try' | 'found' | 'neither'; mods: string[]; fixed: string[]; total: number; left: number; tries: number }
export type ModView = 'mine' | 'browse'
type NativeMod = ModFile & { folder: string; shadowed: boolean; viaViceHook: boolean }
type Vise = {
  enabled: boolean; canToggle: boolean; pluginsDir: string; scriptsDir: string
  watch: boolean; plugins: ModFile[]; scripts: ModFile[]; packages?: ModFile[]
}
export interface ModList {
  profiles?: ModProfiles | null
  folders: { path: string; exists: boolean; default: boolean; fromEnv: boolean }[]
  mods: NativeMod[]
  noMods: boolean
  warnings: string[]
  vise: Vise | null
  updates: Record<string, ModSource | null>
  origins?: Record<string, ModOrigin>
  packages?: ModPackage[]
  /** Files added by hand that a list knows. */
  known?: Record<string, { id: string; name: string; version: string }>
  clashes?: Clash[]
  hunt?: Hunt | null
}

// Each row is bound to the exact file shown. A rescan or reordering never
// retargets a click to another file at the same position.
export type ModChange =
  | { kind: 'native' | 'vise' }
  | { kind: 'file'; path: string }
  | { kind: 'plugin' | 'script'; name: string }
  | { kind: 'package'; id: string }
  /** A VISE package that was added by hand. */
  | { kind: 'folder'; name: string }

const SITES: Record<string, string> = { 'github.com': 'GitHub', 'codeberg.org': 'Codeberg' }

/** The site a mod came from, by the name people know it by. */
export function siteName(host: string): string {
  return SITES[host] ?? host
}

function siteBadge(host: string): string {
  const name = host ? siteName(host) : t('Unknown')
  const tone = [...host].reduce((sum, letter) => sum + letter.charCodeAt(0), 0) % 4
  return `<span class="mod-site${host ? '' : ' is-unknown'}" data-tone="${tone}"><i aria-hidden="true">${esc(host ? name[0].toUpperCase() : '?')}</i><bdi>${esc(name)}</bdi></span>`
}

const title = (name: string) => name.replace(/\.[^.]+$/, '').replaceAll('_', ' ')

export function modFiles(list: ModList | undefined): ModFile[] {
  return list ? [...list.mods, ...(list.vise?.plugins ?? []), ...(list.vise?.scripts ?? []), ...(list.vise?.packages ?? [])] : []
}

export const packageKey = (item: ModPackage) => `pkg:${item.id}\n${item.version}`

/** Ids of whole mods that have a newer version. */
export function packageUpdates(list: ModList | undefined, checks: ModChecks): string[] {
  return (list?.packages ?? []).filter(item => {
    const result = checks.get(packageKey(item))
    return typeof result === 'object' && result.available === true
  }).map(item => item.id)
}

/** Paths of the single files that have a newer release. */
export function pendingUpdates(list: ModList | undefined, checks: ModChecks): string[] {
  return modFiles(list).map(file => file.path).filter(path => {
    const source = list?.updates?.[path]
    const result = source ? checks.get(checkKey(source)) : undefined
    return typeof result === 'object' && result.available === true
  })
}

function viewSwitch(view: ModView, updates: number) {
  const button = (id: ModView, label: string, badge = '') =>
    `<button type="button" id="mods-view-${id}" data-action="mods-view" data-view="${id}" aria-pressed="${view === id}">${esc(label)}${badge}</button>`
  return `<div class="mod-views" role="group" aria-label="${esc(t('Mods'))}">
    ${button('browse', t('Browse'))}
    ${button('mine', t('My mods'), updates ? `<span class="badge">${updates}</span>` : '')}
  </div>`
}

function clashNote(clashes: Clash[]) {
  return clashes.length ? `<section class="mod-alert" aria-label="${esc(t('Mods that share a key'))}">
    <h2>${esc(t('Mods that share a key'))}</h2>
    <ul>${clashes.map(({ key, mods }) => `<li><kbd>${esc(key)}</kbd> <bdi>${esc(mods.join(', '))}</bdi></li>`).join('')}</ul>
    <p>${esc(t('One press works in all of them. Change the key in the settings file of one mod. Keys fixed inside a mod’s code do not show here.'))}</p>
  </section>` : ''
}

function huntCard(hunt: Hunt, busy: boolean) {
  const button = (answer: string, label: string, style = '') =>
    `<button type="button" class="btn ${style}" id="mods-hunt-${answer}" data-action="mods-hunt" data-answer="${answer}" ${busy ? 'disabled' : ''}>${esc(label)}</button>`
  const names = (mods: string[]) => `<bdi>${esc(mods.join(', '))}</bdi>`
  const body = hunt.state === 'try' ? `
      <h2>${esc(t('Try {0}: play the game now', hunt.tries + 1))}</h2>
      <p>${hunt.mods.length ? `${esc(t('On for this try'))}: ${names(hunt.mods)}` : esc(t('All of your mods are off for this try, to see if they are the cause.'))}</p>
      ${hunt.fixed.length ? `<p>${esc(t('Always on, because other mods need them'))}: ${names(hunt.fixed)}</p>` : ''}
      <p>${esc(t('Play until it would usually crash, then come back. Tries left at most: {0}', hunt.left))}</p>
      <div class="mod-buttons">${button('crashed', t('It crashed'), 'primary')}${button('fine', t('It ran fine'), 'primary')}${button('stop', t('Turn everything back on'))}</div>`
    : hunt.state === 'found' ? `
      <h2>${esc(t('Found it'))}</h2>
      <p>${names(hunt.mods)}</p>
      <p>${esc(t('The game ran without this and crashed with it. It may only crash together with another mod. Look for an update, or leave it off.'))}</p>
      <div class="mod-buttons">${button('keep', t('Keep it off'), 'primary')}${button('stop', t('Turn everything back on'))}</div>`
      : `
      <h2>${esc(t('Your mods are not the cause'))}</h2>
      <p>${esc(t('The game also crashed with all of them off. Check System and Logs next.'))}</p>
      <div class="mod-buttons">${button('stop', t('Turn everything back on'), 'primary')}</div>`
  return `<section class="mod-alert is-hunt" role="status">${body}</section>`
}

export function renderMods(list: ModList | undefined, extra: string, nativeOff: boolean, busy: boolean,
  { checks = new Map(), progress, view = 'mine', store }: { checks?: ModChecks; progress?: string; view?: ModView; store?: Store } = {}) {
  const sources = list?.updates ?? {}
  const linked = Object.values(sources).some(Boolean)
  const refresh = `<button type="button" class="btn" id="mods-refresh" data-action="mods-refresh">${icons.refresh}${esc(linked ? t('Check for updates') : t('Refresh'))}</button>`
  if (!list) return refresh
  const packages = list.packages ?? []
  const newer = packageUpdates(list, checks)
  const updates = pendingUpdates(list, checks).length + newer.length
  const jobs = store?.jobs ?? new Map<string, string>()
  if (view === 'browse' && store) return renderBrowse(store, { list, jobs, busy: busy || !!list.hunt, updates: new Set(newer) }, viewSwitch('browse', updates))
  const hunt = list.hunt
  const stopped = busy
  // The search decides which mods are on until it ends.
  if (hunt) busy = true
  const locked = busy ? 'disabled' : ''
  const owned = new Set(packages.flatMap(item => item.files))
  const openButton = (kind: string, label: string) =>
    `<button type="button" class="btn" data-action="mods-open" data-folder="${kind}" id="mods-open-${kind}">${icons.folder}${esc(label)}</button>`
  const disabled = nativeOff || list.noMods
  const paused = t('Inactive')
  function toggle(label: string, change: ModChange, checked: boolean, off = false) {
    return renderSwitch('mod', encodeURIComponent(JSON.stringify(change)), label, checked, busy || off)
  }
  function row(label: string, change: ModChange, checked: boolean, note = '', off = false) {
    return `<label class="mod-row"><span><bdi>${esc(label)}</bdi>${note ? `<small>${esc(note)}</small>` : ''}</span>
      ${toggle(label, change, checked, off)}</label>`
  }
  function tile(file: ModFile, change: ModChange, note: string) {
    const path = file.path
    const source = sources[path]
    const result = source ? checks.get(checkKey(source)) : undefined
    const action = (kind: string, label: string, text: string, style: string) =>
      `<button type="button" class="${style}" data-action="mods-${kind}" id="mods-${kind}-${encodeURIComponent(path)}"
        data-path="${esc(path)}" aria-label="${esc(label + ' · ' + file.name)}" title="${esc(label)}" ${locked}>${text}</button>`
    const status = typeof result === 'string' ? `<small class="mod-failure">${esc(t('Check failed'))} · ${esc(t(result))}</small>`
      : result?.available === null ? `<small>${esc(t('Latest release: {0}', result.tag))}</small>`
        : result?.available === false ? `<small class="mod-current">${esc(t('Up to date'))}</small>` : ''
    const update = typeof result === 'object' && result.available
      ? action('update', t('Update to {0}', result.tag), `${icons.download}<span>${esc(t('Update to {0}', result.tag))}</span>`, 'mod-update') : ''
    const managed = Object.hasOwn(sources, path)
    const known = list!.known?.[path]
    const adopt = known && !update ? action('adopt', t('Get updates'), `${icons.refresh}<span>${esc(t('Get updates'))}</span>`, 'mod-update') : ''
    return `<article class="mod-tile${file.enabled ? '' : ' is-off'}">
      <label title="${esc(file.name)}">${modArt(file.name)}
        <span class="mod-tile-name"><bdi>${esc(title(file.name))}</bdi></span>
        ${known && !note ? `<small>${esc(t('Looks like {0}', known.name + (known.version ? ' ' + known.version : '')))}</small>`
          : status && (!note || note === paused) ? status : note ? `<small class="mod-note">${esc(note)}</small>` : `<small><bdi>${esc(file.name)}</bdi></small>`}
        <span class="mod-tile-foot">${siteBadge(list!.origins?.[path]?.from ?? '')}${toggle(file.name, change, file.enabled, file.conflict)}</span>
      </label>
      ${update}${adopt}${managed ? action('details', t('Details'), icons.info, 'mod-more') : ''}
    </article>`
  }
  /** One tile for everything a mod brought. */
  function packageTile(item: ModPackage) {
    const files = modFiles(list).filter(file => item.files.includes(file.path))
    const loader = item.id === 'vise' && list!.vise
    const on = loader ? loader.enabled : files.some(file => file.enabled)
    const result = checks.get(packageKey(item))
    const job = jobs.get(item.id)
    const missing = item.needs[0]
    const button = (kind: string, label: string, text: string, style: string, id = item.id, off = busy) =>
      `<button type="button" class="${style}" data-action="mods-${kind}" id="mods-${kind}-${esc(item.id)}" data-id="${esc(id)}"${kind === 'get' ? ` data-job="${esc(id)}"` : ''}
        aria-label="${esc(label + ' · ' + item.name)}" title="${esc(label)}" ${off ? 'disabled' : ''}>${text}</button>`
    const pill = (kind: string, label: string, id = item.id, off = busy) => button(kind, label, `${icons.download}<span>${esc(label)}</span>`, 'mod-update', id, off)
    const small = (text: string, style = '') => `<small${style ? ` class="${style}"` : ''}>${text}</small>`
    const usesVise = files.length && files.every(file => !list!.mods.some(native => native.path === file.path))
    const note = missing ? t('Needs {0}', item.needs.map(need => need.name).join(', '))
      : disabled && !loader && !usesVise && files.length ? paused : usesVise && !loader && !list!.vise?.enabled ? paused : ''
    return `<article class="mod-tile${on ? '' : ' is-off'}">
      <label title="${esc(item.name)}">${picture(item.name, item.image)}
        <span class="mod-tile-name"><bdi>${esc(item.name)}</bdi></span>
        ${note ? small(esc(note), 'mod-note') : typeof result === 'string' ? small(`${esc(t('Check failed'))} · ${esc(t(result))}`, 'mod-failure')
          : result?.available === null ? small(esc(t('Latest release: {0}', result.tag)))
            : result?.available === false ? small(esc(t('Up to date')), 'mod-current') : small(`<bdi>${esc(item.version || `${t('Installed version')}: ${t('Unknown')}`)}</bdi>`)}
        <span class="mod-tile-foot">${siteBadge(item.from)}${files.length || loader
          ? toggle(item.name, { kind: 'package', id: item.id }, on, !!loader && !loader.canToggle) : ''}</span>
      </label>
      ${job !== undefined ? pill('get', job, item.id, true)
        : missing ? jobs.has(missing.id) ? pill('get', jobs.get(missing.id)!, missing.id, true) : missing.ready ? pill('get', t('Add {0}', missing.name), missing.id) : ''
          : newer.includes(item.id) && typeof result === 'object' ? pill('get', t('Update to {0}', result.tag)) : ''}
      ${button('package', t('Details'), icons.info, 'mod-more')}
    </article>`
  }
  const conflict = t('File conflict')
  const tiles = (html: string) => `<div class="mod-tiles">${html}</div>`
  const add = `<button type="button" class="mod-add" id="mods-add" data-action="mods-add" ${locked}>${icons.download}
    <b>${esc(t('Add a file'))}</b><span>${esc(t('Pick a mod you already downloaded: ZIP, 7Z, RAR or the mod itself.'))}</span></button>`
  const nativeTiles = [...list.folders].sort((a, b) => Number(b.default) - Number(a.default)).map(dir => {
    const files = list.mods.filter(file => file.folder === dir.path && !owned.has(file.path))
    if (!files.length && !dir.default) return ''
    // Files are added to the default folder, which needs no heading of its own.
    return (dir.default ? '' : `<h2>${esc(dir.fromEnv ? 'LARP_MODS_DIR' : t('Extra mods folder'))}</h2>`) + tiles((dir.default ? packages.map(packageTile).join('') : '') + files.map(file =>
      tile(file, { kind: 'file', path: file.path }, file.conflict ? conflict : file.shadowed ? t('Duplicate name')
        : disabled ? paused : file.viaViceHook ? 'ViceHook' : '')).join('') + (dir.default ? add : ''))
  }).join('')
  const vise = list.vise
  function group(kind: 'plugin' | 'script' | 'folder', files: ModFile[]) {
    const inactive = !vise?.enabled || (kind === 'script' &&
      !vise.plugins.some(file => file.enabled && file.name.toLowerCase() === 'vise-luau.asi'))
    return files.length ? `<h3>${esc(kind === 'plugin' ? t('Plugins') : kind === 'script' ? t('Scripts') : t('Mod packages'))}</h3>` + tiles(files.map(file =>
      tile(file, { kind, name: file.name }, file.conflict ? conflict : inactive ? paused : '')).join('')) : ''
  }
  const visePanel = vise ? `
    <section class="mod-group">
      ${packages.some(item => item.id === 'vise') ? '' : row('VISE', { kind: 'vise' }, vise.enabled, vise.canToggle ? '' : t('Check the VISE installation.'), !vise.canToggle)}
      ${group('plugin', vise.plugins.filter(file => !owned.has(file.path)))}
      ${group('script', vise.scripts.filter(file => !owned.has(file.path)))}
      ${group('folder', (vise.packages ?? []).filter(file => !owned.has(file.path)))}
      ${vise.scripts.length ? `<p class="mod-hint">${esc(t('Scripts require vise-luau.asi.'))} ${vise.watch ? '' : esc(t('Live reload is off.'))}</p>` : ''}
    </section>` : ''
  // A mod with several files counts once. VISE is what others run on.
  const loose = list.mods.filter(file => !owned.has(file.path))
  const native = packages.map(item => list.mods.filter(file => item.files.includes(file.path))).filter(files => files.length)
  const on = loose.filter(file => file.enabled && !file.conflict && !file.shadowed).length + native.filter(files => files.some(file => file.enabled)).length
  const total = loose.length + native.length
  const status = !total ? t('No native mods found.') : disabled ? t('Mods are off') : t('Mods on: {0} of {1}', on, total)
  const updateAll = updates > 1
    ? `<button type="button" class="btn primary" id="mods-update-all" data-action="mods-update-all" ${locked}>${icons.download}${esc(t('Update {0} mods', updates))}</button>` : ''
  return `<div class="mods-page">
    <div class="mod-bar">
      <h1>${esc(t('My mods'))}</h1>
      ${profileBar(list.profiles, busy)}
      <span class="mod-gap"></span>
      ${updateAll}${viewSwitch('mine', updates)}
    </div>
    <div class="mod-status">
      <p role="status">${esc(progress || (stopped ? t('Mods can be changed once the current task is done.') : status))}</p>
      ${row(t('Native mods'), { kind: 'native' }, !disabled, list.noMods ? 'LARP_NO_MODS=1' : '', list.noMods)}
    </div>
    ${list.warnings.length ? `<details class="mod-warning"><summary>${esc(t('Check your mod folders.'))}</summary>
      ${list.warnings.map(warning => `<bdi class="mod-path">${esc(t(warning))}</bdi>`).join('')}</details>` : ''}
    ${hunt ? huntCard(hunt, stopped) : clashNote(list.clashes ?? [])}
    <section class="mod-group${disabled ? ' is-off' : ''}">
      ${list.folders.length ? nativeTiles : `<p class="mod-hint">${esc(t('Check the game folder and Cider core in Settings → Launcher → Folders.'))}</p>`}
    </section>
    ${visePanel}
    <section class="mod-folders" aria-label="${esc(t('Folders'))}">
      <div class="mod-buttons">
        ${list.folders.some(dir => dir.default) ? openButton('default', t('Open mods folder')) : ''}
        ${vise ? openButton('plugins', t('Plugins')) + openButton('scripts', t('Scripts')) : ''}
        ${refresh}
        ${hunt ? '' : `<button type="button" class="btn" id="mods-hunt-start" data-action="mods-hunt" data-answer="start" ${busy || disabled ? 'disabled' : ''}>${icons.search}${esc(t('Find the mod that crashes the game'))}</button>`}
        <button type="button" class="btn" data-tab="Logs" title="${esc(t('Some mods may not have loaded. Logs says which.'))}">${icons.console}${esc(t('Logs'))}</button>
      </div>
      ${list.folders.filter(dir => dir.default).map(dir => `<div class="mod-extra"><div><strong>${esc(t('Mods folder'))}</strong>
        <p>${esc(t('You can also copy .dll and .asi files here yourself.'))}</p><bdi class="mod-path" dir="ltr">${esc(dir.path)}</bdi></div></div>`).join('')}
      <div class="mod-extra">
        <div><strong>${esc(t('Extra mods folder'))}</strong>
          <p>${esc(t('You do not need one. Mods from this folder load first.'))}</p>
          ${extra ? `<bdi class="mod-path" dir="ltr">${esc(extra)}</bdi>` : ''}</div>
        <div class="mod-buttons">
          ${list.folders.some(dir => !dir.default) ? openButton('extra', t('Open folder')) : ''}
          ${extra ? `<button type="button" id="mods-clear" class="btn" data-action="mods-clear" ${locked}>${esc(t('Clear'))}</button>` : ''}
          <button type="button" id="mods-browse" class="btn" data-action="mods-browse" ${locked}>${esc(t('Browse'))}</button>
        </div>
      </div>
    </section>
  </div>`
}

export type ModProfiles = { active: string; saved: string[]; pending: boolean }

function profileBar(profiles: ModProfiles | null | undefined, busy: boolean) {
  const active = profiles?.active ?? 'Default'
  const names = [...new Set([active, ...(profiles?.saved ?? [])])]
  const disabled = busy ? 'disabled' : ''
  if (profiles === null) return `<p role="alert">${esc(t('The profile could not be opened.'))} (mod-profiles.json)</p>`
  if (profiles?.pending) return `<div class="mod-recover" role="alert">
    <p>${esc(t('Changing the mod profile was cut off half way. Go back to the earlier choice of mods.'))}</p>
    <button type="button" class="btn" data-action="mods-restore" ${disabled}>${esc(t('Restore mod profile'))}</button></div>`
  const options = ['Default', ...names.filter(n => n !== 'Default').sort((a, b) => a.localeCompare(b))]
    .map(name => `<option value="${esc(name)}" dir="auto"${name === active ? ' selected' : ''}>${esc(name === 'Default' ? t('Default') : name)}</option>`)
  const manage = active === 'Default' ? '' : ['rename', 'delete'].map(kind => {
    const label = esc(kind === 'rename' ? t('Rename profile') : t('Delete profile'))
    return `<button type="button" class="btn icon-only ghost" id="mods-${kind}" data-action="mods-${kind}" aria-label="${label}" title="${label}" ${disabled}>
      ${kind === 'rename' ? icons.edit : icons.trash}</button>`
  }).join('')
  return `<div class="mod-profile" title="${esc(t('Your switches are saved in this profile and count from the next start.'))}">
    <div class="select-wrap"><select id="mod-profile" class="select-native" data-mod-profile aria-label="${esc(t('Mod profiles'))}" ${disabled}>
      ${options.join('')}<option value="">${esc(t('New profile'))}</option></select></div>${manage}
  </div>`
}
