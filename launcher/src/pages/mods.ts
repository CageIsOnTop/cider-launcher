import { t } from '../i18n'
import { esc } from '../ui'
import { modArt } from '../mod-art'
import { currentLook, LOOKS, PAGE, picture, renderResults, type Catalog, type ModLook, type ModSort, type ModText, type Store } from '../mod-store'
import type { ModChecks, ModReport, ModSource, ModUpdate, ModView } from '../mods'
import { setNotice } from '../feedback'
import { checkKey, modFiles, packageKey, packageUpdates, pendingUpdates, renderMods, siteName, type ModChange, type ModList } from '../mods'
import { saveConfig } from '../persistence'
import { el, profileEditBlocked, tx } from '../render'
import { state } from '../state'
import { type Page, views } from '../views'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { confirmAction } from '../confirm'
import { flushPendingWrites } from '../flush'
import { t as profileText } from '../i18n'
import type { Config } from '../types'
import type { ModPackage, ModProfiles } from '../mods'

function modsLocked(): boolean {
  return profileEditBlocked()
}

async function refreshMods(): Promise<void> {
  const id = ++state.modsRequest
  const root = state.config.paths.larpExe
  const extra = state.config.paths.modsDir
  try {
    const [next, profiles] = await Promise.all([
      invoke<ModList>('list_mods', { config: state.config }),
      invoke<ModProfiles>('list_mod_profiles').catch(() => null),
    ])
    next.profiles = profiles
    if (id !== state.modsRequest || root !== state.config.paths.larpExe || extra !== state.config.paths.modsDir) return
    state.mods = next
    progress = ''
    if (state.tab !== 'Mods') return
    views.renderPane()
    // The lists tell what a mod is and whether it is up to date.
    if (Date.now() - listed > LISTS_LAST) {
      const before = listed
      void loadCatalog().then(() => { if (listed !== before && state.tab === 'Mods' && !state.modsBusy) void refreshMods() })
    } else void checkUpdates()
  } catch (error) {
    if (id === state.modsRequest && state.tab === 'Mods') setNotice(error, true)
  }
}

/** Whether the change could begin. Something else may have started while a dialog was open. */
async function changeMods(action: () => Promise<unknown>, status = ''): Promise<boolean> {
  if (modsLocked()) {
    views.renderPane()
    setNotice(t('Mods can be changed once the current task is done.'), true)
    return false
  }
  state.modsBusy = true
  progress = status
  ++state.modsRequest
  const focusId = document.activeElement?.id
  if (state.tab === 'Mods') views.renderPane()
  try {
    await action()
  } catch (error) {
    setNotice(error, true)
  } finally {
    progress = ''
    state.modsBusy = false
    state.runtimeAuto?.settled()
    await refreshMods()
    if (state.tab === 'Mods' && focusId && document.activeElement === document.body) el(focusId)?.focus({ preventScroll: true })
  }
  return true
}

async function setMod(change: ModChange, enabled: boolean): Promise<void> {
  switch (change.kind) {
    case 'native': {
      const previous = state.config.launch.disableNativeMods
      state.config.launch.disableNativeMods = !enabled
      try { await saveConfig('Native mods') }
      catch (error) { state.config.launch.disableNativeMods = previous; throw error }
      break
    }
    case 'file':
      await invoke('toggle_mod', { config: state.config, path: change.path, enabled })
      break
    case 'vise':
      await invoke('toggle_vise', { config: state.config, enabled })
      break
    case 'package':
      await invoke('toggle_package', { config: state.config, id: change.id, enabled })
      break
    case 'plugin':
    case 'script':
      await invoke('toggle_vise_item', { config: state.config, kind: change.kind, name: change.name, enabled })
      break
    case 'folder':
      await invoke('toggle_vise_item', { config: state.config, kind: 'package', name: change.name, enabled })
  }
}

type ProfileAction = { kind: 'create' | 'rename' | 'select'; name: string } | { kind: 'delete' | 'restore' }

async function editModProfile(action: ProfileAction): Promise<void> {
  await changeMods(async () => {
    state.editingProfile = true
    views.updateChrome()
    try {
      if (state.pendingPaths?.size && (await Promise.all(state.pendingPaths)).includes(false)) return
      await flushPendingWrites()
      if (state.saveError) throw profileText('Save failed')
      const run = state.configQueue.then(async () => {
        const active = state.mods?.profiles?.active
        if (!active) throw 'profile-missing'
        const next = await invoke<Config>('edit_mod_profile', { config: state.config, action, active })
        // Only the local native flag belongs in config. Preserve newer, unrelated edits.
        state.config.launch.disableNativeMods = next.launch.disableNativeMods
      })
      state.configQueue = run.then(() => undefined, () => undefined)
      await run
      setNotice()
    } catch (error) {
      if (error === 'profile-name') throw profileText('A profile name needs 1 to 40 characters.')
      if (error === 'profile-duplicate') throw profileText('You already have a profile with that name.')
      if (error === 'profile-missing') throw profileText('The profile could not be opened.') + ' ' + profileText('Refresh')
      if (error === 'profile-recovery') throw profileText('Changing the mod profile was cut off half way. Go back to the earlier choice of mods.')
      throw profileText('The profile could not be saved.') + ' ' + String(error)
    } finally {
      state.editingProfile = false
      views.updateChrome()
    }
  })
}

async function manageProfile(action: string, selected?: string): Promise<void> {
  if (modsLocked()) return
  const active = state.mods?.profiles?.active ?? 'Default'
  if (action === 'mods-restore') return editModProfile({ kind: 'restore' })
  if (action === 'mods-select') {
    if (selected && selected !== active) await editModProfile({ kind: 'select', name: selected })
    return
  }
  if (action === 'mods-delete') {
    if (await confirmAction(profileText('Delete profile'), tx('Delete “{0}” and go back to the Default mod profile?', active),
      profileText('Delete profile')) && active === state.mods?.profiles?.active) await editModProfile({ kind: 'delete' })
    return
  }
  const rename = action === 'mods-rename'
  const prompt = confirmAction(rename ? profileText('Rename profile') : profileText('New profile'),
    `${rename ? '' : `<p>${tx('In a new profile, all mods and loaders start switched off.')}</p>`}
    <input class="input" id="mod-profile-name" maxlength="40" autocomplete="off" dir="auto"
      aria-label="${tx('Profile name')}" placeholder="${tx('Profile name')}">`, profileText('Save profile'))
  const input = el<HTMLInputElement>('mod-profile-name')
  if (!input) return
  if (rename) input.value = active
  input.focus()
  input.select()
  input.onkeydown = event => {
    if (event.key === 'Enter' && !event.isComposing) {
      event.preventDefault()
      input.closest('dialog')?.close('confirm')
    }
  }
  if (await prompt && active === (state.mods?.profiles?.active ?? 'Default')) {
    await editModProfile({ kind: rename ? 'rename' : 'create', name: input.value.trim() })
  }
}

async function chooseModFolder(clear: boolean): Promise<void> {
  const old = state.config.paths.modsDir
  const selected = clear ? '' : await open({ directory: true, multiple: false, defaultPath: old || undefined })
  if (typeof selected !== 'string') return
  state.config.paths.modsDir = selected ? await invoke<string>('check_mods_dir', { config: state.config, path: selected }) : ''
  try { await saveConfig('Extra mods folder') }
  catch (error) { state.config.paths.modsDir = old; throw error }
}

const checks: ModChecks = new Map()
let progress = ''
let view: ModView = 'mine'

function renderModsPage(): string {
  return renderMods(state.mods, state.config.paths.modsDir, state.config.launch.disableNativeMods, modsLocked(), { checks, progress, view, store })
}

function repositoryDialog(path: string, source?: ModSource | null): Promise<{ repo: string | null; version: string } | undefined> {
  const dialog = document.createElement('dialog')
  dialog.className = 'save-confirm mod-dialog'
  dialog.setAttribute('aria-labelledby', 'mod-dialog-title')
  dialog.innerHTML = `<form method="dialog">
    <h2 id="mod-dialog-title">${esc(t('Link a repository'))}</h2>
    <bdi class="mod-path" dir="ltr">${esc(path)}</bdi>
    <label><bdi>GitHub / Forgejo</bdi>
      <input name="repo" dir="ltr" required maxlength="240" autocomplete="off" autofocus spellcheck="false"
        placeholder="https://github.com/owner/repo" value="${esc(source?.repo ?? '')}"></label>
    <p>${esc(t('Use owner/repo or an HTTPS repository URL on github.com or codeberg.org.'))}</p>
    <label>${esc(t('Installed version (optional)'))}
      <input name="version" dir="ltr" maxlength="255" placeholder="v1.0.0" value="${esc(source?.version ?? '')}"></label>
    <p>${esc(t('A link belongs to one file. If you replaced the file, look over its link and version.'))}</p>
    <p>${esc(t('Mods can run code, so only link repositories you trust. You can leave the version empty.'))}</p>
    <div class="version-actions">
      <button class="btn sm primary" value="save">${esc(t('Save link'))}</button>
      ${source ? `<button class="btn sm" formnovalidate value="unlink">${esc(t('Unlink'))}</button>` : ''}
      <button class="btn sm" formnovalidate value="cancel">${esc(t('Cancel'))}</button>
    </div></form>`
  document.body.append(dialog)
  return new Promise(resolve => {
    dialog.onclose = () => {
      const data = new FormData(dialog.querySelector('form')!)
      dialog.remove()
      resolve(dialog.returnValue === 'unlink' ? { repo: null, version: '' }
        : dialog.returnValue === 'save' ? { repo: String(data.get('repo')).trim(), version: String(data.get('version') ?? '').trim() }
          : undefined)
    }
    dialog.showModal()
  })
}

async function checkUpdates(): Promise<void> {
  const sources = state.mods?.updates ?? {}
  const tasks: { key: string; ask: () => Promise<ModUpdate | string> }[] = []
  for (const [path, source] of Object.entries(sources)) {
    if (source) tasks.push({ key: checkKey(source), ask: () => invoke<ModUpdate>('check_mod_update', { config, path }) })
  }
  for (const item of state.mods?.packages ?? []) {
    if (!item.listed && !item.repo) continue
    tasks.push({ key: packageKey(item), ask: async () => ({ source: { repo: item.repo, version: item.version }, ...await invoke<Omit<ModUpdate, 'source'>>('check_package', { id: item.id }) }) })
  }
  const waiting = tasks.filter(task => !checks.has(task.key))
  updateModsBadge()
  if (!waiting.length) return
  const config = structuredClone(state.config)
  const request = state.modsRequest
  let done = 0
  // Keep the number of simultaneous metadata requests bounded. A broken
  // repository must not hide updates from other authors.
  const pending = waiting.values()
  async function worker() {
    for (const { key, ask } of pending) {
      if (request !== state.modsRequest) return
      const result = await ask().catch(error => String(error))
      // The page was read again meanwhile, which starts the missing checks itself.
      if (request !== state.modsRequest) return
      checks.set(key, result)
      progress = ++done < waiting.length ? `${t('Checking…')} ${done}/${waiting.length}` : ''
      updateModsBadge()
      if (state.tab === 'Mods') views.renderPane()
    }
  }
  progress = t('Checking…')
  if (state.tab === 'Mods') views.renderPane()
  await Promise.all([worker(), worker(), worker()])
}

function updateModsBadge(): void {
  const badge = el('nav-badge-mods')
  const tab = el('tab-Mods')
  if (!badge || !tab) return
  const count = pendingUpdates(state.mods, checks).length + packageUpdates(state.mods, checks).length
  badge.hidden = !count
  badge.textContent = String(count)
  tab.title = t('Mods') + (count ? ` · ${t('Mod updates')} · ${count}` : '')
  if (count) tab.setAttribute('aria-description', `${t('Mod updates')} · ${count}`)
  else tab.removeAttribute('aria-description')
}

async function updateMods(paths: string[]): Promise<void> {
  const failed: string[] = []
  for (const [index, path] of paths.entries()) {
    const source = state.mods?.updates[path]
    if (!source) continue
    if (paths.length > 1) {
      progress = `${t('Updating…')} ${index + 1}/${paths.length}`
      if (state.tab === 'Mods') views.renderPane()
    }
    try {
      const tag = await invoke<string>('update_mod', { config: state.config, path })
      const updated = { repo: source.repo, version: tag }
      checks.set(checkKey(updated), { source: updated, tag, available: false })
    } catch (error) {
      failed.push(t(String(error)))
      // One mod that cannot be updated leaves the others to go on.
    }
  }
  if (failed.length) throw [...new Set(failed)].join(' ')
  setNotice(t('Updated. The old version is kept, so you can go back in Details.'))
}

async function updateAll(): Promise<void> {
  const paths = pendingUpdates(state.mods, checks)
  const failed: string[] = []
  for (const id of packageUpdates(state.mods, checks)) {
    // One mod that cannot be updated leaves the others to go on.
    try { await getMod(id) } catch (error) { failed.push(t(String(error))) }
  }
  if (paths.length) await changeMods(() => updateMods(paths), t('Updating…'))
  if (failed.length) throw [...new Set(failed)].join(' ')
}

const jobs = new Map<string, string>()
/** A mod that another one needs, to the one the player asked for. */
const askedFor = new Map<string, string>()

function setJob(id: string, label: string): void {
  jobs.set(id, label)
  for (const button of document.querySelectorAll<HTMLButtonElement>('.mods-page [data-job]')) {
    if (button.dataset.job !== id) continue
    button.disabled = true
    const text = button.querySelector('span')
    if (text) text.textContent = label
  }
}

/** Only labels change during a download, so the page keeps its place. */
export function modProgress({ id, done, size }: { id: string; done: number; size: number }): void {
  const label = size && done >= size ? t('Checking…') : `${size ? Math.floor(done / size * 100) : 0} %`
  for (const key of [id, askedFor.get(id)]) if (key && jobs.has(key)) setJob(key, label)
}

function trusted(): boolean {
  try { return localStorage.getItem('mods-understood') === '1' } catch { return false }
}

/** Ask when there is something to decide, and always the first time. */
async function agree(report: ModReport, byHand: boolean): Promise<{ needs: boolean } | undefined> {
  const replaced = !report.installed && report.files.some(file => file.replaces)
  const edited = report.files.some(file => file.edited)
  if (!byHand && trusted() && report.scanned && !replaced && !edited && !report.left.length && !report.needs.length) return { needs: false }
  const ready = report.needs.filter(need => need.ready)
  const missing = report.needs.filter(need => !need.ready)
  const names = (needs: typeof ready) => `<bdi>${esc(needs.map(need => need.name).join(', '))}</bdi>`
  const files = report.files.map(file => `<li><bdi dir="ltr">${esc(file.name)}</bdi>${file.edited
    ? ` <small>${tx('You changed this file. The new version replaces it, and yours is kept.')}</small>` : file.replaces && !report.installed
    ? ` <small>${tx('Replaces the one you have. The old one is kept.')}</small>` : ''}</li>`).join('')
  const prompt = confirmAction(edited ? `${t('Update')} · ${report.name}` : t('Add {0}', report.name), `
    <p>${tx('Downloaded from')}: <bdi>${esc(report.from ? siteName(report.from) : t('Unknown'))}</bdi></p>
    ${ready.length ? `<label class="mod-check"><input type="checkbox" id="mod-needs" checked><span>${tx('Also add what it needs')}: ${names(ready)}</span></label>` : ''}
    ${missing.length ? `<p class="mod-note">${tx('It also needs this, which you must get yourself')}: ${names(missing)}</p>` : ''}
    ${report.files.length ? `<details class="mod-files"${report.files.length < 7 || edited ? ' open' : ''}><summary>${tx('Files: {0}', String(report.files.length))}</summary><ul>${files}</ul></details>` : ''}
    ${report.left.length ? `<p class="mod-note">${tx('Left out, because these are programs or can stand in for system files')}: <bdi dir="ltr">${esc(report.left.join(', '))}</bdi>. ${tx('The mod may not work fully without them.')}</p>` : ''}
    <p>${report.scanned ? tx('Windows Security checked this download and found nothing.') : tx('Windows Security did not check this download.')}</p>
    <p>${tx('Mods can do anything on your PC. Only add mods you trust.')}</p>`, edited ? t('Update') : t('Add'))
  const box = el<HTMLInputElement>('mod-needs')
  if (!await prompt) return
  try { localStorage.setItem('mods-understood', '1') } catch { /* asks again next time */ }
  return { needs: box?.checked ?? false }
}

/** Put a mod that was read and checked in its folders, after what it needs. */
async function finishAdding(report: ModReport, byHand = false): Promise<void> {
  if (byHand && report.installed && !report.files.length) {
    await invoke('cancel_mod', { token: report.token })
    setNotice(t('You already have this mod.'))
    return
  }
  const reports: ModReport[] = []
  try {
    // Another Cider folder may still be selected, and its mods folder is not the one beside this launcher.
    if (state.coreMismatch) throw t('Choose which Cider to use at the top of the window first. Mods go in the mods folder beside it.')
    const answer = await agree(report, byHand)
    if (!answer) return
    const wanted = answer.needs ? report.needs.filter(need => need.ready).map(need => need.id) : []
    for (const id of wanted) {
      if (reports.some(item => item.id === id)) continue
      askedFor.set(id, report.id)
      const need = await invoke<ModReport>('prepare_mod', { config: state.config, id })
      reports.unshift(need)
      // The list grows while it is read: what one needs can need more.
      wanted.push(...need.needs.filter(more => more.ready).map(more => more.id))
    }
    // Another mod may be on its way into the folders just now.
    while (state.modsBusy) await new Promise(resolve => setTimeout(resolve, 100))
    let failed: unknown
    const began = await changeMods(async () => {
      try {
        for (const item of [...reports, report]) await invoke('install_mod', { config: state.config, token: item.token })
      } catch (error) { failed = error }
    }, t('Saving…'))
    if (!began) return
    if (failed !== undefined) throw failed
    const added = state.mods?.packages?.find(item => item.id === report.id)
    if (added) {
      // VISE loads its own plugins and scripts, whatever this switch says.
      const off = () => (state.config.launch.disableNativeMods || state.mods!.noMods)
        && state.mods!.mods.some(file => added.files.includes(file.path))
      setNotice(report.installed ? t('Updated. The old version is kept, so you can go back in Details.')
        : off() ? t('Added {0}. Native mods are off. Switch them on under My mods to use it.', report.name)
        : t('Added {0}. It loads the next time you play.', report.name))
    }
  } finally {
    // What was added is gone already. This lets go of downloads that were not used.
    for (const { token } of [...reports, report]) void invoke('cancel_mod', { token })
  }
}

/** Download, check and add a mod from a list, or its newer version. */
async function getMod(id: string): Promise<void> {
  if (jobs.has(id)) return
  if (modsLocked()) throw t('Mods can be changed once the current task is done.')
  if (state.coreMismatch) throw t('Choose which Cider to use at the top of the window first. Mods go in the mods folder beside it.')
  setJob(id, '0 %')
  try {
    await finishAdding(await invoke<ModReport>('prepare_mod', { config: state.config, id }))
  } catch (error) {
    // It may have turned out to have nothing to add, and its button then says so.
    if (store.catalog) store.catalog = await invoke<Catalog>('mod_catalog', { ask: false, fresh: false }).catch(() => store.catalog)
    throw error
  } finally {
    jobs.delete(id)
    if (state.tab === 'Mods') views.renderPane()
  }
}

async function addMod(): Promise<void> {
  const path = await open({ multiple: false, filters: [{ name: t('Mods'), extensions: ['zip', '7z', 'rar', 'asi', 'dll', 'luau'] }] })
  if (typeof path !== 'string') return
  try {
    await finishAdding(await invoke<ModReport>('inspect_mod_file', { config: state.config, path }), true)
  } catch (error) { setNotice(error, true) }
}

async function removeMod(id: string): Promise<void> {
  const item = state.mods?.packages?.find(entry => entry.id === id)
  if (!item || !await confirmAction(t('Remove {0}', item.name), `
    ${item.usedBy.length ? `<p class="mod-note">${tx('These mods need it')}: <bdi>${esc(item.usedBy.join(', '))}</bdi></p>` : ''}
    <p>${tx('This deletes the files Cider added and puts back any it replaced. Files you changed, such as settings, stay.')}</p>`, t('Remove'))) return
  await changeMods(async () => {
    const { kept, returned } = await invoke<{ kept: number; returned: number }>('remove_mod', { config: state.config, id })
    setNotice((kept ? t('Removed {0}. Files you changed are still there: {1}', item.name, kept) : t('Removed {0}.', item.name))
      + (returned ? ' ' + t('Your files from before it are back: {0}', returned) : ''))
  }, t('Saving…'))
}

async function adoptMod(path: string): Promise<void> {
  const known = state.mods?.known?.[path]
  if (!known) return
  // Without a matching checksum only the name says what it is.
  if (!known.version && !await confirmAction(t('Is this {0}?', known.name),
    `<p>${tx('Only the file name matches, so Cider cannot tell which version it is. If you agree, Cider looks for updates and can replace it with the newest version.')}</p>`,
    t('Yes, it is'))) return
  await changeMods(() => invoke('adopt_mod', { config: state.config, path }), t('Saving…'))
}

async function searchCrash(answer: string): Promise<void> {
  if (answer === 'start' && !await confirmAction(t('Find the mod that crashes the game'), `
    <p>${tx('Cider turns some of your mods off, you play, and then you say if the game crashed. Each answer rules out about half of them.')}</p>
    <p>${tx('Use this if the game crashes at about the same moment each time. Your mods come back on at the end.')}</p>`, t('Start'))) return
  const tries = state.mods?.hunt?.tries
  await changeMods(() => answer === 'start' ? invoke('start_mod_search', { config: state.config })
    : answer === 'keep' || answer === 'stop' ? invoke('stop_mod_search', { config: state.config, keepOff: answer === 'keep' })
      : invoke('answer_mod_search', { config: state.config, crashed: answer === 'crashed', tries }), t('Saving…'))
}

// ---- Browsing ----

function savedLook(): ModLook {
  try { return LOOKS.find(look => look === localStorage.getItem('mods-look')) ?? 'shelves' } catch { return 'shelves' }
}

const store: Store = { loading: false, query: '', kind: '', source: '', sort: 'popular', look: savedLook(), shown: PAGE, wall: false, jobs }
let listed = 0
const LISTS_LAST = 2 * 3600_000
/** A site that did not answer is asked again sooner, such as after a lost connection. */
const ASK_AGAIN = 5 * 60_000

/** Show the kept lists at once, then ask the sites whose list is due. */
async function loadCatalog(fresh = false): Promise<void> {
  if (store.loading) return
  store.loading = true
  const draw = () => { if (state.tab === 'Mods' && view === 'browse' && !store.open) views.renderPane() }
  try {
    if (!store.catalog) {
      store.catalog = await invoke<Catalog>('mod_catalog', { ask: false, fresh: false })
      draw()
    }
    store.catalog = await invoke<Catalog>('mod_catalog', { ask: true, fresh })
    listed = Date.now() - (store.catalog.sites.some(site => site.error) ? LISTS_LAST - ASK_AGAIN : 0)
  } catch (error) {
    if (state.tab === 'Mods') setNotice(error, true)
  } finally {
    store.loading = false
    draw()
  }
}

async function openListing(id: string): Promise<void> {
  view = 'browse'
  store.open = id
  store.text = undefined
  views.renderPane()
  el('canvas')?.scrollTo(0, 0)
  el('mods-back')?.focus({ preventScroll: true })
  const text = await invoke<ModText>('mod_text', { id }).catch(error => String(error))
  if (typeof text === 'object' && text.nothing) {
    for (const mod of store.catalog?.mods ?? []) if (mod.id === id) mod.ready = false
  }
  if (store.open !== id) return
  store.text = text
  if (state.tab === 'Mods' && view === 'browse') views.renderPane()
}

function drawResults(): void {
  const host = el('mod-results')
  if (host) host.innerHTML = renderResults(store, { list: state.mods, jobs, busy: modsLocked() || !!state.mods?.hunt, updates: new Set(packageUpdates(state.mods, checks)) })
  for (const button of document.querySelectorAll<HTMLElement>('[data-look]')) button.ariaPressed = String(button.dataset.look === currentLook(store))
}

/** Rows keep their place when the page is drawn again. */
const rows = new Map<string, number>()

function wireBrowse(page: HTMLElement): void {
  const filters: Record<string, 'query' | 'kind' | 'source' | 'sort' | undefined> =
    { 'mod-query': 'query', 'mod-kind': 'kind', 'mod-source': 'source', 'mod-sort': 'sort' }
  page.oninput = page.onchange = event => {
    const { id, value } = event.target as HTMLInputElement
    const filter = filters[id]
    // The search box also reports its text when a click leaves it. Drawing the same mods
    // again then would take the clicked one away before the button is let go.
    if (!filter || store[filter] === value) return
    store[filter] = value as ModSort
    store.shown = PAGE
    drawResults()
  }
  page.addEventListener('error', event => { if (event.target instanceof HTMLImageElement) event.target.remove() }, true)
  page.addEventListener('scroll', event => { const row = event.target as HTMLElement; if (row.id) rows.set(row.id, row.scrollLeft) }, true)
  for (const row of page.querySelectorAll<HTMLElement>('.mod-shelf-row[id]')) row.scrollLeft = rows.get(row.id) ?? 0
}

function detailsDialog(path: string): Promise<string> {
  const file = modFiles(state.mods).find(mod => mod.path === path)
  const origin = state.mods?.origins?.[path]
  const source = state.mods?.updates[path]
  const dialog = document.createElement('dialog')
  dialog.className = 'save-confirm mod-dialog mod-details'
  dialog.setAttribute('aria-labelledby', 'mod-dialog-title')
  const fact = (label: string, value: string) => value ? `<dt>${esc(label)}</dt><dd><bdi>${esc(value)}</bdi></dd>` : ''
  const button = (value: string, label: string, style = '') => `<button class="btn sm ${style}" value="${value}">${esc(label)}</button>`
  dialog.innerHTML = `<form method="dialog">
    ${modArt(file?.name ?? path)}
    <h2 id="mod-dialog-title"><bdi>${esc(file?.name ?? path)}</bdi></h2>
    <dl>
      ${fact(t('Downloaded from'), origin?.from ? siteName(origin.from) : t('Unknown'))}
      ${fact(t('Repository'), source?.repo ?? '')}
      ${fact(t('Installed version'), source?.version ?? '')}
      ${fact(t('Added'), origin?.added ? new Date(origin.added * 1000).toLocaleDateString(document.documentElement.lang || undefined) : '')}
      ${fact(t('File'), path)}
    </dl>
    <div class="version-actions">
      ${origin?.page ? button('page', t('Open its page')) : ''}
      ${typeof origin?.previous === 'string' ? button('back', origin.previous ? t('Go back to {0}', origin.previous) : t('Go back to the old file')) : ''}
      ${button('link', t(source ? 'Change the repository' : 'Link a repository'))}
      <button class="btn sm primary" value="close" autofocus>${esc(t('Close'))}</button>
    </div></form>`
  document.body.append(dialog)
  return new Promise(resolve => {
    dialog.onclose = () => { dialog.remove(); resolve(dialog.returnValue) }
    dialog.showModal()
  })
}

function packageDialog(item: ModPackage): Promise<string> {
  const dialog = document.createElement('dialog')
  dialog.className = 'save-confirm mod-dialog mod-details'
  dialog.setAttribute('aria-labelledby', 'mod-dialog-title')
  const fact = (label: string, value: string) => value ? `<dt>${esc(label)}</dt><dd><bdi>${esc(value)}</bdi></dd>` : ''
  const button = (value: string, label: string, style = '') => `<button class="btn sm ${style}" value="${value}">${esc(label)}</button>`
  dialog.innerHTML = `<form method="dialog">
    ${picture(item.name, item.image)}
    <h2 id="mod-dialog-title"><bdi>${esc(item.name)}</bdi></h2>
    <dl>
      ${fact(t('Downloaded from'), item.from ? siteName(item.from) : t('Unknown'))}
      ${fact(t('Repository'), item.repo)}
      ${fact(t('Installed version'), item.version || t('Unknown'))}
      ${fact(t('Added'), item.added ? new Date(item.added * 1000).toLocaleDateString(document.documentElement.lang || undefined) : '')}
      ${fact(t('These mods need it'), item.usedBy.join(', '))}
    </dl>
    <details class="mod-files"><summary>${tx('Files: {0}', String(item.parts.length))}</summary><ul>${item.parts.map(part => `<li><bdi dir="ltr">${esc(part)}</bdi></li>`).join('')}</ul></details>
    <div class="version-actions">
      ${item.listed ? button('about', t('About this mod')) : item.page ? button('page', t('Open its page')) : ''}
      ${typeof item.previous === 'string' ? button('back', item.previous ? t('Go back to {0}', item.previous) : t('Go back to the old file')) : ''}
      ${item.listed ? '' : button('link', t(item.repo ? 'Change the repository' : 'Link a repository'))}
      ${button('remove', t('Remove'))}
      <button class="btn sm primary" value="close" autofocus>${esc(t('Close'))}</button>
    </div></form>`
  dialog.addEventListener('error', event => { if (event.target instanceof HTMLImageElement) event.target.remove() }, true)
  document.body.append(dialog)
  return new Promise(resolve => {
    dialog.onclose = () => { dialog.remove(); resolve(dialog.returnValue) }
    dialog.showModal()
  })
}

async function showPackage(id: string): Promise<void> {
  const item = state.mods?.packages?.find(entry => entry.id === id)
  if (!item) return
  switch (await packageDialog(item)) {
    case 'about':
      await openListing(id)
      break
    case 'page':
      await invoke('open_listing', { id, repository: false })
      break
    case 'back':
      await changeMods(() => invoke('restore_package', { config: state.config, id }), t('Saving…'))
      break
    case 'remove':
      await removeMod(id)
      break
    case 'link': {
      const input = await repositoryDialog(item.name, item.repo ? { repo: item.repo, version: item.version } : null)
      if (input) await changeMods(() => invoke('link_package', { id, ...input }), t('Saving…'))
    }
  }
}

async function showDetails(path: string): Promise<void> {
  switch (await detailsDialog(path)) {
    case 'page':
      await invoke('open_mod_page', { config: state.config, path })
      break
    case 'back':
      await changeMods(() => invoke('restore_mod', { config: state.config, path }), t('Saving…'))
      break
    case 'link': {
      const input = await repositoryDialog(path, state.mods?.updates[path])
      if (input) await changeMods(() => invoke('link_mod', { config: state.config, path, ...input }), t('Saving…'))
    }
  }
}

/** The closest switch in the direction of the arrow, so rows and columns both work. */
function nearest(from: HTMLElement, key: string): HTMLElement | undefined {
  const middle = (item: HTMLElement) => {
    const box = item.getBoundingClientRect()
    return [box.left + box.width / 2, box.top + box.height / 2]
  }
  const [x, y] = middle(from)
  const across = key === 'ArrowLeft' || key === 'ArrowRight'
  const sign = key === 'ArrowLeft' || key === 'ArrowUp' ? -1 : 1
  let best: HTMLElement | undefined
  let least = Infinity
  for (const item of document.querySelectorAll<HTMLElement>('.mods-page :is([data-mod]:enabled, .mod-card-open)')) {
    const [left, top] = middle(item)
    const ahead = (across ? left - x : top - y) * sign
    const aside = Math.abs(across ? top - y : left - x)
    if (ahead < 8 || (across && aside > 40)) continue
    const distance = ahead + aside * 2
    if (distance < least) { best = item; least = distance }
  }
  return best
}

function wireModKeys(): void {
  const page = document.querySelector<HTMLElement>('.mods-page')
  if (page) page.onkeydown = event => {
    const target = event.target as HTMLElement
    if (!target.matches('[data-mod], .mod-card-open')) return
    if (event.key === 'Enter') { if (target.matches('[data-mod]')) target.click(); else return }
    else if (event.key.startsWith('Arrow')) nearest(target, event.key)?.focus()
    else return
    event.preventDefault()
  }
  if (page) wireBrowse(page)
  updateModsBadge()
}

const modsPage: Page = {
  render: renderModsPage, restoreFocus: true, mounted: wireModKeys,
}

async function runModAction(name: string, trigger?: HTMLButtonElement | string): Promise<void> {
  const triggerBtn = typeof trigger === 'string' ? undefined : trigger
  const path = triggerBtn?.dataset.path
  const id = triggerBtn?.dataset.id
  switch (name) {
    case 'mods-view':
      view = triggerBtn?.dataset.view === 'browse' ? 'browse' : 'mine'
      store.open = undefined
      views.renderPane()
      break
    case 'mods-page':
      if (id) await openListing(id)
      break
    case 'mods-back': {
      const from = store.open
      store.open = undefined
      views.renderPane()
      const card = [...document.querySelectorAll<HTMLElement>('.mod-card-open')].find(item => item.dataset.id === from)
      card?.scrollIntoView({ block: 'center' })
      card?.focus({ preventScroll: true })
      break
    }
    case 'mods-more':
      store.shown += PAGE
      drawResults()
      document.querySelectorAll<HTMLElement>('#mod-results .mod-card-open')[store.shown - PAGE]?.focus()
      break
    case 'mods-shelf':
      store.kind = triggerBtn?.dataset.kind ?? ''
      store.sort = (triggerBtn?.dataset.sort ?? 'popular') as ModSort
      store.shown = PAGE
      store.wall = true
      views.renderPane()
      el('mod-query')?.scrollIntoView({ block: 'start' })
      el('mod-kind')?.focus({ preventScroll: true })
      break
    case 'mods-look': {
      const look = LOOKS.find(item => item === triggerBtn?.dataset.look) ?? 'shelves'
      // Shelves cannot show a search, so choosing them ends it.
      if (look === 'shelves') Object.assign(store, { query: '', kind: '', sort: 'popular' })
      Object.assign(store, { look, wall: false, shown: PAGE })
      try { localStorage.setItem('mods-look', look) } catch { /* this session only */ }
      views.renderPane()
      break
    }
    case 'mods-reset':
      Object.assign(store, { query: '', kind: '', source: '', sort: 'popular', wall: false, shown: PAGE })
      views.renderPane()
      el('mod-query')?.focus()
      break
    case 'mods-relist':
      void loadCatalog(true)
      views.renderPane()
      break
    case 'mods-visit':
      if (id) await invoke('open_listing', { id, repository: triggerBtn?.dataset.repo === '1' })
      break
    case 'mods-get':
      if (id) await getMod(id)
      break
    case 'mods-package':
      if (id) await showPackage(id)
      break
    case 'mods-remove':
      if (id && !modsLocked()) await removeMod(id)
      break
    case 'mods-adopt':
      if (path && !modsLocked()) await adoptMod(path)
      break
    case 'mods-hunt':
      if (!modsLocked()) await searchCrash(triggerBtn?.dataset.answer ?? '')
      break
    case 'mods-add':
      if (!modsLocked()) await addMod()
      break
    case 'mods-details':
      if (path && !modsLocked()) await showDetails(path)
      break
    case 'mods-update':
      if (path) await changeMods(() => updateMods([path]), t('Updating…'))
      break
    case 'mods-update-all':
      await updateAll()
      break
    case 'mods-refresh':
      checks.clear()
      await refreshMods()
      break
    case 'mods-open':
      await invoke('open_mods_folder', { config: state.config, kind: triggerBtn?.dataset.folder })
      break
    case 'mods-clear':
    case 'mods-browse':
      await changeMods(() => chooseModFolder(name === 'mods-clear'))
      break
    case 'mods-restore':
    case 'mods-new':
    case 'mods-select':
    case 'mods-rename':
    case 'mods-delete':
      // The list showed its last row. Put the active profile back before asking.
      if (trigger === '') views.renderPane()
      await manageProfile(name, typeof trigger === 'string' ? trigger : undefined)
      break
  }
}

export { changeMods, modsPage, refreshMods, runModAction, setMod }
