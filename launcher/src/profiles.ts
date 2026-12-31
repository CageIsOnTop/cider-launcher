// Named and shareable settings profiles, adapted from @kenmadev's PR #521.
import { invoke } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import { confirmAction } from './confirm'
import { icons } from './controls'
import { dropdownTarget, syncDropdowns } from './dropdown'
import { setNotice } from './feedback'
import { t } from './i18n'
import { flushPendingWrites } from './flush'
import { el, profileEditBlocked, tx } from './render'
import { showSettingsCode } from './settings-code'
import { state } from './state'
import type { Config, Values } from './types'
import { esc } from './ui'
import { views } from './views'
import { clearTrimUndo } from './vram-fit'

function profileLabel(name: string): string {
  if (name === 'Default') return t('Default')
  const shared = /^Shared settings(?: \((\d+)\))?$/.exec(name)
  if (shared) return t('Shared settings') + (shared[1] ? ` (${shared[1]})` : '')
  const automatic = /^Profile ([1-9]\d*)$/.exec(name)
  return automatic ? t('Profile {0}', automatic[1]) : name
}

function renderProfileSelect(id: string): string {
  const names = new Set([state.config.activeProfile, ...Object.keys(state.config.profiles)])
  names.delete('Default')
  const ordered = ['Default', ...[...names].sort((a, b) => a.localeCompare(b))]
  return `<div class="select-wrap">
    <select id="${id}" class="select-native" data-profile-select aria-label="${tx('Settings profile')}">
      ${ordered.map(name => `<option value="${esc(name)}"${name === state.config.activeProfile ? ' selected' : ''}>${esc(profileLabel(name))}</option>`).join('')}
      <option value="">${tx('New profile')}</option>
    </select>
    <span class="select-chevron" aria-hidden="true">${icons.chevron}</span>
  </div>`
}

export function renderPlayProfiles(): string {
  const compact = state.config.activeProfile === 'Default' && Object.keys(state.config.profiles).length <= 1
  return `<div class="section-head">
    <span class="section-title">${tx('Settings profile')}</span>
    <button type="button" class="link-btn" data-action="manage-profiles">${tx('Manage profiles')}${icons.arrowRight}</button>
  </div>${compact ? '' : `<div class="quick-item">
    <small class="quick-copy quick-hint">${tx('Pick which settings your next game uses.')}</small>
    <div class="quick-pair">${renderProfileSelect('play-profile')}</div>
  </div>`}`
}

// Preserve the focused slider or text field on the first automatic save.
function refreshProfileControls(): void {
  const play = el('play-profiles')
  if (play) {
    play.innerHTML = renderPlayProfiles()
    syncDropdowns(play)
  }
  const bar = el('settings-profile-bar')
  if (bar) {
    bar.innerHTML = renderProfileControls()
    syncDropdowns(bar)
    const caption = el('profile-caption')
    if (caption) caption.textContent = profileLabel(state.config.activeProfile)
  }
  views.updateChrome()
}

function showProfileEditor(kind: 'create' | 'rename'): void {
  const form = el<HTMLFormElement>('new-profile')
  const input = el<HTMLInputElement>('profile-name')
  if (!form || !input || profileEditBlocked()) return
  form.dataset.kind = kind
  input.setAttribute('aria-label', kind === 'rename' ? t('Rename profile') : t('New profile'))
  form.hidden = false
  input.value = kind === 'rename' ? profileLabel(state.config.activeProfile) : ''
  input.focus()
  input.select()
}

type ProfileAction = { kind: 'create' | 'import' | 'code' | 'rename' | 'select'; name: string } | { kind: 'delete' }

function profileError(error: unknown): string {
  if (typeof error === 'string' && error.startsWith('profile-field:')) {
    try {
      const detail = JSON.parse(error.slice('profile-field:'.length))
      if (Array.isArray(detail) && detail.length === 4 && detail.every(part => typeof part === 'string')) {
        const [kind, field, value, expected] = detail
        switch (kind) {
          case 'invalid': return t('{1} cannot be {0}. It must be {2}.', value, field, expected)
          case 'string': return t('{0} is not a valid value for {1}. It must be text in quotes.', value, field)
          case 'object': return t('{0} is not a valid value for {1}. It must be a JSON object.', value, field)
          case 'unknown': return t('Take out {0} (value {1}). Cider does not know this field.', field, value)
          case 'duplicate': return t('{0} is in the file twice, here with value {1}. Keep one of them.', field, value)
          case 'missing': return t('The field {0} is missing. Add it.', field)
        }
      }
    } catch {
      // A malformed native error must not interrupt selector recovery.
    }
    return t('That is not a profile file Cider can use. Choose a JSON file of at most 256 KiB.')
  }
  switch (error) {
    case 'profile-name': return t('A profile name needs 1 to 40 characters.')
    case 'profile-duplicate': return t('You already have a profile with that name.')
    case 'profile-root': return t('A profile file must hold one JSON object.')
    case 'invalid-profile': return t('That is not a profile file Cider can use. Choose a JSON file of at most 256 KiB.')
    case 'settings-code-none': return t('There is no Cider code in this text.')
    case 'settings-code-broken': return t('This code is incomplete or mistyped. Copy it again.')
    case 'settings-code-newer': return t('This code needs a newer version of Cider.')
    case 'profile-data': return t('settings.ini needs a data folder. Choose one in Settings → Launcher → Folders.')
    case 'profile-busy': return t('Profiles can be changed once the current task is done.')
    case 'profile-rollback': return t('settings.ini could not be put back. Look over your settings before you play.')
    default: return t('The profile could not be saved.')
  }
}

type ProfileOperation = ProfileAction | { kind: 'export'; path: string }

async function editProfile(action: ProfileOperation): Promise<void> {
  if (profileEditBlocked()) {
    for (const select of document.querySelectorAll<HTMLSelectElement>('[data-profile-select]')) {
      select.value = state.config.activeProfile
      syncDropdowns(select)
    }
    return
  }
  // Match the native name check without stripping joiners from visible names.
  if ((action.kind === 'create' || action.kind === 'rename') &&
      !/[^\s\p{Cc}\p{Cf}\p{Default_Ignorable_Code_Point}\u2800]/u.test(action.name)) {
    setNotice(profileError('profile-name'), true)
    el('profile-name')?.focus()
    return
  }
  state.editingProfile = true
  views.updateChrome()
  try {
    // Include pending config, bindings and debounced settings.ini writes.
    // A retry from the previous profile must never run against the next one.
    if (state.pendingPaths?.size && (await Promise.all(state.pendingPaths)).includes(false)) return
    await flushPendingWrites()
    if (state.saveError) {
      setNotice(t('Save failed'), true)
      return
    }
    if (action.kind === 'export') {
      await invoke('export_profile', { path: action.path, config: state.config })
      setNotice(t('Profile exported.'))
      return
    }
    // Serialize profile mutations on configQueue so a concurrent theme click
    // cannot snapshot and overwrite the outgoing profile map.
    let result: [Config, Values] | undefined
    const run = (state.configQueue ?? Promise.resolve()).then(async () => {
      result = await invoke<[Config, Values]>('edit_profile', { config: state.config, action })
      state.config = result[0]
    })
    state.configQueue = run.then(() => undefined, () => undefined)
    await run
    const [next, titleSettings] = result!
    state.settingsRequest++
    state.config = next
    state.values = titleSettings
    state.runtimeAuto?.changed()
    state.settingsLoaded = true
    state.saveFlashText = ''
    clearTrimUndo(true)
    setNotice()
    views.renderPane()
  } catch (error) {
    setNotice(action.kind === 'export' ? t('The profile could not be exported.') : profileError(error), true)
    el('notice')?.scrollIntoView({ block: 'nearest' })
  } finally {
    state.editingProfile = false
    state.runtimeAuto?.settled()
    views.updateChrome()
    for (const select of document.querySelectorAll<HTMLSelectElement>('[data-profile-select]')) {
      select.value = state.config.activeProfile
      syncDropdowns(select)
    }
    const form = el('new-profile')
    if (form && !form.hidden) el('profile-name')?.focus({ preventScroll: true })
    else dropdownTarget(el(state.tab === 'Play' ? 'play-profile' : 'settings-profile'))?.focus({ preventScroll: true })
  }
}

function renderProfileControls(): string {
  const isDefault = state.config.activeProfile === 'Default' ? ' disabled' : ''
  return `<fieldset class="profile-controls" id="profile-controls" aria-label="${tx('Settings profile')}">
        <p class="profile-note">
          <label for="settings-profile">${tx('Settings profile')}</label><br>
          ${tx('Every change is saved to the selected profile right away.')}
        </p>
        <form class="profile-editor" id="new-profile" hidden>
          <input class="input" id="profile-name" maxlength="40" required autocomplete="off" dir="auto"
            aria-label="${tx('Profile name')}" placeholder="${tx('Profile name')}">
          <button type="submit" class="btn sm icon-only primary" aria-label="${tx('Save profile')}" title="${tx('Save profile')}">${icons.check}</button>
        </form>
        ${renderProfileSelect('settings-profile')}
        <button type="button" class="btn sm icon-only" data-action="profile-import"
          aria-label="${tx('Import profile')}" title="${tx('Import profile')}">${icons.download}</button>
        <button type="button" class="btn sm icon-only" data-action="profile-export"
          aria-label="${tx('Export profile')}" title="${tx('Export profile')}">${icons.upload}</button>
        <button type="button" class="btn sm icon-only" data-action="profile-rename"
          aria-label="${tx('Rename profile')}" title="${tx('Rename profile')}"${isDefault}>${icons.edit}</button>
        <button type="button" class="btn sm icon-only" data-action="profile-delete"
          aria-label="${tx('Delete profile')}" title="${tx('Delete profile')}"${isDefault}>${icons.trash}</button>
        <button type="button" class="btn sm" data-action="profile-code">${icons.code}${tx('Settings code')}</button>
      </fieldset>`
}

async function runProfileAction(name: string): Promise<void> {
  if (profileEditBlocked()) return
  const selected = state.config.activeProfile
  const filters = [{ name: t('Settings profile'), extensions: ['json'] }]
  try {
    switch (name) {
      case 'profile-import': {
        const path = await open({ title: t('Import profile'), filters })
        if (typeof path === 'string') await editProfile({ kind: 'import', name: path })
        break
      }
      case 'profile-export': {
        const filename = profileLabel(selected).replace(/[<>:"/\\|?*\x00-\x1f]/g, '-').replace(/[. ]+$/, '') || 'cider'
        const reserved = /^(?:con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³])(?:\.|$)|^launcher-config$/i.test(filename)
        const path = await save({
          title: t('Export profile'),
          defaultPath: `${reserved ? 'cider-' : ''}${filename}.json`,
          filters,
        })
        if (path && selected === state.config.activeProfile) await editProfile({ kind: 'export', path })
        break
      }
      case 'profile-code': {
        // The code is of what is saved: wait for a slider still being saved.
        await flushPendingWrites()
        const code = await showSettingsCode(profileError)
        if (code) await editProfile({ kind: 'code', name: code })
        break
      }
      case 'profile-rename':
        showProfileEditor('rename')
        break
      case 'profile-delete':
        if (await confirmAction(t('Delete profile'), tx('Delete “{0}” and use the default settings again?', profileLabel(selected)),
          t('Delete profile')) && selected === state.config.activeProfile) {
          await editProfile({ kind: 'delete' })
        }
        break
    }
  } catch {
    setNotice(name === 'profile-export' ? t('The profile could not be exported.') : t('The profile could not be opened.'), true)
  }
}

export { profileLabel, editProfile, profileEditBlocked, refreshProfileControls, renderProfileControls, renderProfileSelect, runProfileAction, showProfileEditor }
