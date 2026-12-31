import { icons } from '../controls'
import { t } from '../i18n'
import { type PagefilePreview, type DxrPreview, type SetupCheck, type SetupOutcome, type SetupPreview } from '../types'
import { esc } from '../ui'

// Reviewed PC Setup changes: an exact preview first, then one Windows
// prompt, then a calm result. Nothing here builds the change itself; the
// backend computes it and accepts only the token of the preview shown.

const tx = (source: string, ...args: (string | number)[]): string => esc(t(source, ...args))

/** Before/after entries with removed and added lines marked. */
function renderEntries(lines: string[] | null, other: string[] | null, mark: 'removed' | 'added'): string {
  if (lines === null) return `<p class="review-empty">${tx('(no value)')}</p>`
  if (!lines.length) return `<p class="review-empty">${tx('(no pagefile)')}</p>`
  const sign = mark === 'added' ? '+' : '−'
  return `<ul class="review-lines">${lines.map(line => {
    const changed = !(other ?? []).some(entry => entry.toLowerCase() === line.toLowerCase())
    const label = changed ? (mark === 'added' ? t('Added') : t('Removed')) : ''
    return `<li${changed ? ` class="review-${mark}"` : ''}><span class="review-sign" aria-hidden="true">${changed ? sign : ''}</span><bdi dir="ltr">${esc(line)}</bdi>${changed ? `<span class="visually-hidden"> (${esc(label)})</span>` : ''}</li>`
  }).join('')}</ul>`
}

function renderFacts(points: string[]): string {
  return `<ul class="review-facts">${points.join('')}</ul>`
}

const fact = (icon: string, text: string): string => `<li>${icon}<span>${text}</span></li>`

function pagefileBody(preview: PagefilePreview): { heading: string, body: string, action: string } {
  const restore = preview.kind === 'restore'
  const heading = restore ? t('Bring back your earlier pagefile settings')
    : preview.kind === 'convert' ? t('Let Windows manage the pagefile on {0}', preview.target)
      : t('Add a pagefile on {0}', preview.target)
  const intro = restore ? tx('This puts back the exact pagefile settings Cider saved before its change.')
    : preview.kind === 'convert' ? tx('Windows decides the size of the pagefile on {0} from now on. Nothing else about your pagefiles changes.', preview.target)
      : tx('Windows makes a pagefile on {0} ({1} GB free) and lets it grow when the game needs memory. Nothing else about your pagefiles changes.', preview.target, preview.targetFreeGb ?? '?')
  const notes: string[] = []
  if (preview.notes.includes('stillGrows')) notes.push(`<p class="review-note">${tx('This adds room on another drive. The pagefile you have can still grow as well.')}</p>`)
  if (preview.notes.includes('windowsDrive')) notes.push(`<p class="review-note">${tx('Windows only saves crash reports when the Windows drive has a pagefile. If you want those, add one there too.')}</p>`)
  const body = `
    <p>${intro}</p>
    <div class="review-diff">
      <section aria-label="${tx('Before')}"><h3>${tx('Before')}</h3>${renderEntries(preview.before, preview.after, 'removed')}</section>
      <section aria-label="${tx('After')}"><h3>${tx('After')}</h3>${renderEntries(preview.after, preview.before, 'added')}</section>
    </div>
    <p class="review-caption">${tx('How Windows lists its pagefiles: drive, first size and largest size in MB. 0 0 means Windows decides.')}</p>
    ${notes.join('')}
    ${renderFacts([
      fact(icons.setup, tx('Windows will ask once for permission.')),
      fact(icons.refresh, tx('It counts after you restart Windows.')),
      restore ? '' : fact(icons.revert, tx('Restore previous on this page undoes it at any time.')),
    ])}`
  return { heading, body, action: restore ? t('Restore') : t('Apply change') }
}

function dxrBody(preview: DxrPreview): { heading: string, body: string, action: string } {
  const restore = preview.kind === 'restore'
  const off = preview.prior === 'localOff' ? t('Off, in this profile') : t('Off, from NVIDIA\'s settings for all programs')
  const rows = [
    [t('App'), `<bdi dir="ltr">${esc(preview.app)}</bdi><small class="review-path"><bdi dir="ltr">${esc(preview.exe)}</bdi></small>`],
    [t('NVIDIA profile'), `<bdi dir="ltr">${esc(preview.profile)}</bdi>`],
    [t('DXR now'), esc(restore ? t('On (set by Cider)') : off)],
    [t('DXR after'), esc(restore ? off : t('On, only in this profile'))],
  ]
  const body = `
    <p>${restore
      ? tx('NVIDIA\'s ray tracing (DXR) setting for {0} goes back to what it was, and the game runs without ray-traced lighting again.', preview.app)
      : tx('Cider changes one NVIDIA driver setting, for {0} only. Other games and your global NVIDIA settings stay as they are.', preview.app)}</p>
    <dl class="review-table">${rows.map(([label, value]) => `<div><dt>${esc(label)}</dt><dd>${value}</dd></div>`).join('')}</dl>
    ${renderFacts([
      fact(icons.setup, tx('Windows will ask once for permission.')),
      fact(icons.refresh, tx('If the game is open, close it. The change counts from the next start.')),
      restore ? '' : fact(icons.revert, tx('Restore previous on this page undoes it at any time.')),
    ])}`
  return {
    heading: restore ? t('Undo the DXR change') : t('Switch DXR on for {0}', preview.app),
    body,
    action: restore ? t('Restore') : t('Turn on DXR'),
  }
}

/** Shows the preview and resolves true only on an explicit Apply. */
export function confirmSetupPreview(id: string, preview: SetupPreview): Promise<boolean> {
  const { heading, body, action } = id === 'dxr' ? dxrBody(preview as DxrPreview) : pagefileBody(preview as PagefilePreview)
  const dialog = document.createElement('dialog')
  dialog.className = 'setup-review'
  dialog.setAttribute('aria-labelledby', 'setup-review-heading')
  dialog.setAttribute('aria-describedby', 'setup-review-body')
  dialog.innerHTML = `
    <h2 id="setup-review-heading">${esc(heading)}</h2>
    <div id="setup-review-body">${body}</div>
    <form method="dialog" class="version-actions">
      <button class="btn sm" value="cancel" autofocus>${tx('Cancel')}</button>
      <button class="btn sm primary" value="confirm">${esc(action)}</button>
    </form>`
  // Ignore a held Enter so one key press can never confirm twice.
  dialog.onkeydown = event => {
    if (event.repeat && (event.key === 'Enter' || event.key === ' ')) event.preventDefault()
  }
  document.body.append(dialog)
  return new Promise(resolve => {
    dialog.addEventListener('close', () => {
      dialog.remove()
      resolve(dialog.returnValue === 'confirm')
    }, { once: true })
    dialog.showModal()
  })
}

/** The message for an outcome, and whether it is an error. Cancel is neutral. */
export function setupOutcomeText(id: string, restore: boolean, result: SetupOutcome): { text: string, error: boolean } {
  const code = result.code == null ? '' : String(result.code)
  const pagefile = id === 'pagefile'
  switch (result.outcome) {
    case 'configured':
      return { text: pagefile ? t('The pagefile is set up. Restart Windows to finish.') : t('DXR is on for the game. It counts from the next start.'), error: false }
    case 'restored':
      return { text: pagefile ? t('Your earlier pagefile settings are back. Restart Windows to finish.') : t('The DXR setting is back as it was. It counts from the next start.'), error: false }
    case 'cancelled':
      return { text: t('You said no to the Windows prompt, so nothing was changed.'), error: false }
    case 'stale':
    // The helper found no valid single-use approval for this preview.
    case 'notApproved':
      return { text: t('Your PC changed while you were looking at this, so nothing was done. Look at it once more.'), error: true }
    // Another administrator step held the PC Setup lock for too long.
    case 'busy':
      return { text: t('The launcher is still busy with something else'), error: true }
    case 'conflict':
      return { text: t('The setting was changed outside Cider, so nothing was changed. Check it by hand.'), error: true }
    case 'outstanding':
      return { text: t('An earlier Cider change is still in place. Restore it first.'), error: true }
    case 'nothingToRestore':
      return { text: t('No earlier settings to bring back.'), error: false }
    case 'backupFailed':
      return { text: t('Nothing was changed, because the way back could not be saved.'), error: true }
    case 'denied':
      return { text: t('Windows did not allow it. Nothing was changed.'), error: true }
    case 'writeFailed':
      return { text: t('Windows turned the change down. Nothing was changed.'), error: true }
    case 'readFailed':
      return { text: t('Nothing was changed, because the present setting could not be read.'), error: true }
    case 'verifyFailed':
    case 'verifyUnknown':
      return { text: restore ? t('Cider could not tell if the old setting is back. Look at it yourself before you play.')
        : t('The change is made, but Cider could not check it. Press Recheck, or go back with Restore previous.'), error: true }
    case 'timeout':
      return { text: t('The step that needs permission took too long. Press Recheck before you try again.'), error: true }
    default:
      return { text: t('The change did not start (error {0}). Nothing was changed.', code || '?'), error: true }
  }
}

/** Manual steps for rows Cider does not change itself. */
const guides: Record<string, { intro?: string, steps: string[] }> = {
  'pagefile-manual': {
    steps: [
      'Press Windows + R, type SystemPropertiesPerformance, then press Enter.',
      'Go to the Advanced tab. Under Virtual memory, click Change.',
      'Pick a drive with a lot of free space and System managed size. Click Set, then OK.',
      'Restart Windows. Then press Recheck all.',
    ],
  },
  'pagefile-no-drive': {
    intro: 'No drive has enough free space for Cider to add a pagefile safely (about 30 GB). Free up space and press Recheck all, or set it by hand:',
    steps: [
      'Press Windows + R, type SystemPropertiesPerformance, then press Enter.',
      'Go to the Advanced tab. Under Virtual memory, click Change.',
      'Pick a drive with a lot of free space and System managed size. Click Set, then OK.',
      'Restart Windows. Then press Recheck all.',
    ],
  },
  'dxr-recheck': {
    steps: [
      'Update your graphics driver and restart Windows.',
      'Press Recheck all.',
      'Still no answer? Add launcher.log to your report.',
    ],
  },
  'dxr-driver': {
    steps: [
      'Update your graphics driver.',
      'In Windows Settings, open System, Display, Graphics and set cider.exe to High performance.',
      'Restart Cider and press Recheck all.',
    ],
  },
  'dxr-nvidia-manual': {
    intro: 'Cider only changes this itself when cider.exe has an NVIDIA profile of its own. To change it by hand:',
    steps: [
      'Open NVIDIA Profile Inspector and select the profile that contains cider.exe.',
      'Look for the setting DXR (ID 0x00DE429A). Write down its value, so you can go back.',
      'In that profile only, set it to enabled (1). Then click Apply changes.',
      'Close Cider completely, start it again and press Recheck all.',
    ],
  },
}

export function renderSetupGuide(check: SetupCheck): string {
  const guide = check.guide ? guides[check.guide] : undefined
  if (!guide) return ''
  return `<details class="setup-guide">
    <summary>${icons.info}<span>${tx('Do it by hand')}</span></summary>
    ${guide.intro ? `<p>${tx(guide.intro)}</p>` : ''}
    <ol>${guide.steps.map(step => `<li>${tx(step)}</li>`).join('')}</ol>
  </details>`
}

export const SETUP_GUIDE_KEYS = Object.keys(guides)
export const SETUP_GUIDE_STRINGS = Object.values(guides).flatMap(guide => [...(guide.intro ? [guide.intro] : []), ...guide.steps])
