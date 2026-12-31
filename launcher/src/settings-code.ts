// The picture settings as a short code to send, and the box to paste one in.
import { invoke } from '@tauri-apps/api/core'
import { icons, launchFields, segmentedTitleControls } from './controls'
import { t } from './i18n'
import { settingCopy } from './pages/settings/copy'
import { formatChoiceLabel, tx } from './render'
import { state } from './state'
import { esc } from './ui'

export type CodeChange = { key: string; from: string; to: string }
type Preview = { changes: CodeChange[]; newer: number }

/** A setting's value in the words of its row in Settings. */
export function codeValue(key: string, value: string): string {
  const field = launchFields.find(field => field.key === key)
  const launch = field?.choices?.find(([id]) => id === value)
  if (launch) return t(launch[1])
  const choice = segmentedTitleControls[key]?.find(option => (option.matches ?? [option.value]).includes(value))
  if (choice) return t(choice.label)
  if (value === 'default') return t(state.definitions.get(key)?.advanced ? 'Console' : 'Default')
  return value === 'on' || value === 'off' ? t(value === 'on' ? 'On' : 'Off') : formatChoiceLabel(value)
}

export function renderCodeChanges({ changes, newer }: Preview): string {
  const left = newer ? `<p class="mod-note">${tx('Left out, because they need a newer Cider: {0}', newer)}</p>` : ''
  if (!changes.length) return `<p>${tx('These are the picture settings you already use.')}</p>${left}`
  const rows = changes.map(({ key, from, to }) => {
    const label = settingCopy[key]?.label ?? state.definitions.get(key)?.label ?? key
    return `<dt>${tx(label)}</dt><dd><s><bdi>${esc(codeValue(key, from))}</bdi></s> <b><bdi>${esc(codeValue(key, to))}</bdi></b></dd>`
  })
  return `<p>${tx('Settings that will change: {0}', changes.length)}</p>${left}<dl tabindex="0" aria-label="${tx('Settings that will change: {0}', changes.length)}">${rows.join('')}</dl>`
}

/** Resolves to the text to add as a new profile, or undefined. */
export async function showSettingsCode(explain: (error: unknown) => string): Promise<string | undefined> {
  const code = await invoke<string>('settings_code', { config: state.config })
  const dialog = document.createElement('dialog')
  dialog.className = 'save-confirm code-dialog'
  dialog.setAttribute('aria-labelledby', 'code-title')
  dialog.innerHTML = `<form method="dialog">
    <h2 id="code-title">${tx('Settings code')}</h2>
    <p>${tx('A short code for your picture settings. Send yours to someone, or paste one to try their settings.')}</p>
    <label for="code-mine">${tx('Your code')}</label>
    <div class="code-mine">
      <textarea class="input" id="code-mine" readonly rows="2" dir="ltr" spellcheck="false">${esc(code)}</textarea>
      <button type="button" class="btn sm" id="code-copy">${icons.copy}<span>${tx('Copy')}</span></button>
    </div>
    <p>${tx('Your resolution, frame rate, HDR, keys, folders and mods are never in it.')}</p>
    <label for="code-theirs">${tx('Paste a code')}</label>
    <textarea class="input" id="code-theirs" rows="2" dir="ltr" spellcheck="false" autocomplete="off" maxlength="8000"
      placeholder="CIDER1-…" aria-describedby="code-result"></textarea>
    <div id="code-result" role="status"></div>
    <div class="version-actions">
      <button class="btn sm" value="cancel">${tx('Close')}</button>
      <button class="btn sm primary" value="add" id="code-add" disabled>${tx('Add as a new profile')}</button>
    </div></form>`
  const part = <T extends HTMLElement>(id: string) => dialog.querySelector<T>('#' + id)!
  const mine = part<HTMLTextAreaElement>('code-mine')
  const theirs = part<HTMLTextAreaElement>('code-theirs')
  const result = part('code-result')
  const add = part<HTMLButtonElement>('code-add')
  mine.onfocus = () => mine.select()
  part('code-copy').onclick = async () => {
    try {
      await navigator.clipboard.writeText(code)
      part('code-copy').querySelector('span')!.textContent = t('Copied')
    } catch {
      // The box is selected, so Ctrl+C still copies it.
      mine.focus()
    }
  }
  let asked = 0
  theirs.oninput = async () => {
    const turn = ++asked
    const text = theirs.value
    add.disabled = true
    result.className = ''
    if (!text.trim()) {
      result.replaceChildren()
      return
    }
    try {
      const preview = await invoke<Preview>('preview_settings_code', { config: state.config, code: text })
      if (turn !== asked) return
      result.innerHTML = renderCodeChanges(preview) +
        (preview.changes.length ? `<p>${tx('Your settings now stay in their own profile, so you can switch back.')}</p>` : '')
      add.disabled = !preview.changes.length
    } catch (error) {
      if (turn !== asked) return
      result.className = 'code-problem'
      result.textContent = explain(error)
    }
  }
  document.body.append(dialog)
  return new Promise(resolve => {
    dialog.onclose = () => {
      dialog.remove()
      resolve(dialog.returnValue === 'add' ? theirs.value : undefined)
    }
    dialog.showModal()
    part('code-copy').focus()
  })
}
