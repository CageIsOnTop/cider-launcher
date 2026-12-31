import { confirmAction } from '../../confirm'
import type { CurrentSaves, ImportPreview, SaveBackup } from '../../api/saves'
import { getLanguage, t } from '../../i18n'
import { tx } from '../../render'
import type { SaveSource } from '../../types'
import { esc } from '../../ui'

export function saveDate(seconds: number | null): string {
  return seconds ? new Date(seconds * 1000).toLocaleString(getLanguage(), {
    dateStyle: 'medium', timeStyle: 'short',
  }) : t('unknown date')
}

export function slotCount(slots: number): string {
  return slots === 1 ? t('1 slot') : t('{0} slots', slots)
}

function confirmChange(heading: string, body: string, action: string): Promise<boolean> {
  return confirmAction(heading, body + `<p>${tx('Cider makes a copy of your saves first.')}</p>`, action)
}

// First run and Saves must show the same comparison and submit the exact preview.
export function confirmSaveImport(preview: ImportPreview): Promise<boolean> {
  const slots = preview.replacedSlots.map(slot =>
    `<li><bdi dir="ltr">${esc(slot.profile)} / ${esc(slot.title)} / ${esc(slot.name)}</bdi></li>`,
  )
  return confirmChange(t('Import saves?'), `
    <p><bdi dir="ltr" class="save-path">${esc(preview.source)}</bdi></p>
    <p>${esc(slotCount(preview.slots))} · ${tx('Newest save {0}', saveDate(preview.newest))}</p>
    ${preview.older ? `<p class="save-warning">${tx('Your own saves are newer. The newest one is from {0}.', saveDate(preview.currentNewest))}</p>` : ''}
    ${slots.length
      ? `<p>${tx('These slots will be overwritten')}</p><ul>${slots.join('')}</ul>`
      : `<p>${tx('None of your slots will be overwritten.')}</p>`}`, t('Import'))
}

export function confirmUseFolder(dataDir: string, current: CurrentSaves | undefined, src: SaveSource): Promise<boolean> {
  const folder = (label: string, path: string, saves?: { slots: number; newest: number | null }) => `
    <p>${label}<br><bdi dir="ltr" class="save-path">${esc(path)}</bdi>${saves
      ? `<br>${esc(slotCount(saves.slots))}${saves.slots ? ` · ${tx('Newest save {0}', saveDate(saves.newest))}` : ''}` : ''}</p>`
  return confirmAction(t('Use this folder?'), `
    ${folder(tx('In use now'), dataDir, current)}
    ${folder(tx('After switching'), src.dataDir, src)}
    <p>${tx('No file is copied or moved. The game saves in the chosen folder from now on, so do not delete it.')}</p>
    <p>${tx('The chosen folder also decides your graphics settings and the game\'s own data. The same goes for your keys, unless they are in the game folder or in a file you picked.')}</p>`, t('Use this folder'))
}

export function confirmSaveRestore(backup: SaveBackup): Promise<boolean> {
  return confirmChange(t('Restore this backup?'), `
    <p>${esc(saveDate(backup.created))} · ${esc(slotCount(backup.slots))}</p>
    <p class="save-path"><bdi dir="ltr">${esc(backup.id)}</bdi></p>
    <p>${tx('All of your saves will be replaced with the ones in this backup.')}</p>`, t('Restore backup'))
}
