import { icons } from './controls'
import { getLanguage, t } from './i18n'
import { markdown } from './markdown'
import { modArt } from './mod-art'
import { esc } from './ui'

export type Listing = {
  id: string; name: string; author: string; about: string; kind: string; site: string; sites: string[]; page: string; repo: string
  version: string; updated: string; listed: string; stars: number; downloads: number; images: string[]
  needs: string[]; keys: string[]; tested: { yes: number; all: number }; ready: boolean; size: number
}
export type Catalog = { mods: Listing[]; sites: { id: string; count: number; at: number; error: string | null }[] }
export type ModText = { about: string; usage: string; changes: string; nothing?: boolean }
export type ModSort = 'popular' | 'new' | 'updated' | 'tested' | 'name'
/** Shelves are rows by theme. The others show every match. */
export const LOOKS = ['shelves', 'large', 'grid', 'list'] as const
export type ModLook = typeof LOOKS[number]
export type Store = {
  catalog?: Catalog
  loading: boolean
  query: string
  kind: string
  /** The site to search, or all of them. */
  source: string
  sort: ModSort
  look: ModLook
  shown: number
  /** A shelf was opened to show all of it. */
  wall: boolean
  /** The mod whose page is open. */
  open?: string
  text?: ModText | string
  /** Mods on their way, with what to show. */
  jobs: ReadonlyMap<string, string>
}
export const PAGE = 48
/** What the player has, as far as browsing needs it. */
type Mine = {
  packages?: { id: string; version: string }[]
  known?: Record<string, { id: string }>
  vise?: object | null
}

const kinds = (): [string, string][] => [
  ['gameplay', t('Gameplay')], ['vehicles', t('Vehicles')], ['characters', t('Characters')], ['graphics', t('Graphics')],
  ['audio', t('Sound and music')], ['maps', t('Places')], ['menus', t('Menus')], ['fixes', t('Fixes')],
  ['multiplayer', t('Multiplayer')], ['tools', t('Tools')], ['loaders', t('Loaders')],
]
const SITES: Record<string, string> = { aviary: 'aVIary', portwatch: 'PortWatch', github: 'GitHub' }
const day = (date: string) => date.slice(0, 10)
const fame = (mod: Listing) => mod.downloads + mod.stars * 50
/** Four of five counts for less than forty of fifty. */
const trust = (mod: Listing) => mod.tested.all ? (mod.tested.yes + 1) / (mod.tested.all + 2) : 0

export function searchMods(mods: Listing[], { query, kind, sort, source = '' }: Pick<Store, 'query' | 'kind' | 'sort'> & { source?: string }): Listing[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean)
  const names = new Map(kinds())
  const order: Record<ModSort, (a: Listing, b: Listing) => number> = {
    popular: (a, b) => fame(b) - fame(a),
    new: (a, b) => day(b.listed).localeCompare(day(a.listed)) || fame(b) - fame(a),
    updated: (a, b) => day(b.updated).localeCompare(day(a.updated)) || fame(b) - fame(a),
    tested: (a, b) => trust(b) - trust(a) || fame(b) - fame(a),
    name: (a, b) => a.name.localeCompare(b.name, getLanguage()),
  }
  const rank = (mod: Listing) => {
    const name = mod.name.toLowerCase()
    return !words.length ? 0 : name.startsWith(words[0]) ? 2 : words.every(word => name.includes(word)) ? 1 : 0
  }
  return mods.filter(mod => {
    if (kind && mod.kind !== kind || source && !mod.sites.includes(source)) return false
    const text = [mod.name, mod.author, mod.about, mod.kind, names.get(mod.kind)].join('\n').toLowerCase()
    return words.every(word => text.includes(word))
  }).sort((a, b) => rank(b) - rank(a) || order[sort](a, b) || a.id.localeCompare(b.id))
}

function site(mod: Listing) {
  const tone = { aviary: 0, portwatch: 1 }[mod.site] ?? 2
  const name = SITES[mod.site] ?? mod.site
  return `<span class="mod-site" data-tone="${tone}"><i aria-hidden="true">${esc(name[0].toUpperCase())}</i><bdi>${esc(name)}</bdi></span>`
}

/** The drawn picture stays when there is no other, or it cannot be loaded. */
export function picture(name: string, url?: string | null) {
  return `<span class="mod-picture">${modArt(name)}${url
    ? `<img src="${esc(url)}" alt="" loading="lazy" decoding="async" referrerpolicy="no-referrer">` : ''}</span>`
}

const kilo = (n: number) => new Intl.NumberFormat(getLanguage(), { notation: 'compact' }).format(n)
const has = (list: Mine | undefined, id: string) =>
  list?.packages?.some(item => item.id === id) || Object.values(list?.known ?? {}).some(item => item.id === id) || (id === 'vise' && !!list?.vise)

function addButton(mod: Listing, list: Mine | undefined, jobs: Store['jobs'], busy: boolean, updates: ReadonlySet<string>, large = false) {
  const button = (action: string, label: string, icon: string, off = false, style = 'primary') =>
    `<button type="button" class="btn ${large ? '' : 'sm '}${style}" data-action="${action}" data-id="${esc(mod.id)}" data-job="${esc(mod.id)}"
      id="${action}-${esc(mod.id)}${large ? '-page' : ''}" aria-label="${esc(label + ' · ' + mod.name)}" ${off ? 'disabled' : ''}>${icon}<span>${esc(label)}</span></button>`
  const job = jobs.get(mod.id)
  if (job !== undefined) return button('mods-get', job, '', true)
  if (updates.has(mod.id)) return button('mods-get', t('Update'), icons.download, busy)
  if (has(list, mod.id)) return `<span class="mod-have">${icons.check}${esc(t('You have this'))}</span>`
  if (!mod.ready) return button('mods-visit', t('Open its page'), icons.arrowRight, false, '')
  return button('mods-get', t('Add'), icons.download, busy)
}

function facts(mod: Listing) {
  const parts = [
    mod.downloads ? t('Downloads') + ': ' + kilo(mod.downloads) : '',
    mod.tested.all ? t('{0} of {1} testers say it works', mod.tested.yes, mod.tested.all) : '',
  ].filter(Boolean)
  return parts.join(' · ')
}

type Context = { list?: Mine; jobs: Store['jobs']; busy: boolean; updates: ReadonlySet<string> }

function card(mod: Listing, { list, jobs, busy, updates }: Context) {
  return `<article class="mod-card">
    <button type="button" class="mod-card-open" data-action="mods-page" data-id="${esc(mod.id)}">
      ${picture(mod.name, mod.images[0])}
      <span class="mod-card-text"><strong><bdi>${esc(mod.name)}</bdi></strong>
        <span class="mod-card-about" dir="auto">${esc(mod.about)}</span>
        <small>${esc(facts(mod))}</small></span>
    </button>
    <div class="mod-card-foot">${site(mod)}${addButton(mod, list, jobs, busy, updates)}</div>
  </article>`
}

/** Shelves have no place for matches, so these show as a grid. */
export const currentLook = (store: Store): ModLook =>
  store.look === 'shelves' && (store.wall || store.query.trim() || store.kind || store.sort !== 'popular') ? 'grid' : store.look

/** The grid below the search. Drawn alone while the player types. */
export function renderResults(store: Store, context: Context): string {
  const all = store.catalog?.mods ?? []
  if (!all.length) return `<p class="mod-hint">${esc(store.loading ? t('Reading the mod lists…') : t('No mod list could be read. Check your internet connection and try again.'))}</p>`
  // A mod on several sites carries the name of the one being searched.
  const show = (mod: Listing) => card(store.source ? { ...mod, site: store.source } : mod, context)
  const look = currentLook(store)
  const found = searchMods(all, store)
  if (look !== 'shelves' || !found.length) {
    const narrowed = store.wall || store.query || store.kind || store.source || store.sort !== 'popular'
    return `<div class="mod-found"><p role="status">${esc(found.length ? t('Mods found: {0}', found.length) : t('No mods match your search.'))}</p>
      ${narrowed ? `<button type="button" class="btn sm ghost" id="mods-reset" data-action="mods-reset">${icons.close}${esc(t('Clear search'))}</button>` : ''}</div>
      <div class="mod-tiles is-${look}">${found.slice(0, store.shown).map(show).join('')}</div>
      ${found.length > store.shown ? `<button type="button" class="btn mod-show-more" id="mods-more" data-action="mods-more">${esc(t('Show more'))}</button>` : ''}`
  }
  const shelf = (id: string, title: string, mods: Listing[], data: string) => mods.length > 2 ? `<section class="mod-shelf" aria-labelledby="shelf-${id}-title">
    <div class="mod-shelf-head"><h2 id="shelf-${id}-title">${esc(title)}</h2>
      <button type="button" class="btn sm ghost" id="shelf-${id}-all" data-action="mods-shelf" ${data} aria-label="${esc(t('See all') + ' · ' + title)}">${esc(t('See all'))}</button></div>
    <div class="mod-shelf-row" id="shelf-${id}">${mods.slice(0, 12).map(show).join('')}</div></section>` : ''
  const by = (sort: ModSort, kind = '') => searchMods(all, { query: '', kind, sort, source: store.source })
  const proven = by('tested').filter(mod => mod.tested.all > 2 && mod.tested.yes / mod.tested.all >= 0.8)
  return shelf('popular', t('Most popular'), by('popular').filter(mod => mod.kind !== 'loaders'), 'data-kind=""')
    + shelf('new', t('New'), by('new'), 'data-kind="" data-sort="new"')
    + shelf('tested', t('Tested by players'), proven, 'data-kind="" data-sort="tested"')
    + kinds().map(([kind, label]) => shelf(kind, label, by('popular', kind), `data-kind="${kind}"`)).join('')
}

const drawing = (body: string) => `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" aria-hidden="true">${body}</svg>`
const looks = (): [ModLook, string, string][] => [
  ['shelves', t('Shelves'), drawing('<path d="M2 2.5h5v4H2zM9 2.5h5v4H9zM2 9.5h5v4H2zM9 9.5h5v4H9zM1 8h14"/>')],
  ['large', t('Large pictures'), drawing('<path d="M2 2.5h12v11H2zM2 11l3.5-3.5L8 10l2-2 4 3.5"/>')],
  ['grid', t('Grid'), drawing('<path d="M2 2h3v3H2zM6.5 2h3v3h-3zM11 2h3v3h-3zM2 6.5h3v3H2zM6.5 6.5h3v3h-3zM11 6.5h3v3h-3zM2 11h3v3H2zM6.5 11h3v3h-3zM11 11h3v3h-3z"/>')],
  ['list', t('List'), drawing('<path d="M2 3h3v2.5H2zM2 10.5h3V13H2zM7.5 4.200H14M7.5 11.700H14M1.5 8h13"/>')],
]

/** A well-known mod with a picture, changing as lists are updated. */
function headline(mods: Listing[]) {
  return searchMods(mods, { query: '', kind: '', sort: 'popular' })
    .filter(mod => mod.images.length && mod.ready && !['loaders', 'menus', 'tools'].includes(mod.kind)).slice(0, 30)
    .sort((a, b) => day(b.updated).localeCompare(day(a.updated)))[0]
}

function sitesLine(catalog: Catalog | undefined, loading: boolean) {
  const time = (at: number) => new Date(at * 1000).toLocaleString(getLanguage(), { dateStyle: 'medium', timeStyle: 'short' })
  const line = catalog?.sites.map(item => `<li>${esc(SITES[item.id] ?? item.id)}: ${esc(item.error
    ? `${t('Check failed')} · ${t(item.error)}` : item.at ? `${item.count} · ${time(item.at)}` : t('Unknown'))}</li>`).join('') ?? ''
  return `<section class="mod-folders mod-sources"><ul aria-label="${esc(t('Mods'))}">${line}</ul>
    <button type="button" class="btn" id="mods-relist" data-action="mods-relist" ${loading ? 'disabled' : ''}>${icons.refresh}${esc(loading ? t('Reading the mod lists…') : t('Refresh'))}</button>
    <p class="mod-hint">${esc(t('Mods come from their authors. Being on a list does not mean a mod is safe or works with Cider.'))}</p></section>`
}

export function renderBrowse(store: Store, context: Context, views: string): string {
  if (store.open) {
    const mod = store.catalog?.mods.find(item => item.id === store.open)
    if (mod) return renderPage(mod, store, context)
  }
  const top = headline(searchMods(store.catalog?.mods ?? [], { query: '', kind: '', sort: 'popular', source: store.source }))
    ?? headline(store.catalog?.mods ?? [])
  const hero = `<section class="mod-hero">
    ${top ? picture(top.name, top.images[0]) : modArt('Sunset')}
    <div class="mod-hero-top">${views}</div>
    <div class="mod-hero-text">
      ${top ? `<h1><bdi>${esc(top.name)}</bdi></h1><p dir="auto">${esc(top.about)}</p>
        <div class="mod-buttons">${addButton(top, context.list, context.jobs, context.busy, context.updates, true)}
          <button type="button" class="btn" id="mods-page-top" data-action="mods-page" data-id="${esc(top.id)}">${icons.info}${esc(t('Details'))}</button></div>`
        : `<h1>${esc(t('Search mods'))}</h1><p>${esc(store.loading ? t('Reading the mod lists…') : t('No mod list could be read. Check your internet connection and try again.'))}</p>`}
    </div></section>`
  const option = (value: string, label: string, current: string) => `<option value="${value}"${value === current ? ' selected' : ''}>${esc(label)}</option>`
  return `<div class="mods-page">${hero}
    <div class="mod-search" role="search">
      <input class="input" type="search" id="mod-query" autocomplete="off" spellcheck="false" maxlength="80" dir="auto"
        aria-label="${esc(t('Search mods'))}" placeholder="${esc(t('Search mods'))}" value="${esc(store.query)}">
      <div class="select-wrap"><select class="select-native" id="mod-source" aria-label="${esc(t('All sources'))}">
        ${option('', t('All sources'), store.source)}${(store.catalog?.sites ?? []).map(site =>
          option(site.id, `${SITES[site.id] ?? site.id} (${site.count})`, store.source)).join('')}</select></div>
      <div class="select-wrap"><select class="select-native" id="mod-kind" aria-label="${esc(t('All types'))}">
        ${option('', t('All types'), store.kind)}${kinds().map(([value, label]) => option(value, label, store.kind)).join('')}</select></div>
      <div class="select-wrap"><select class="select-native" id="mod-sort" aria-label="${esc(t('Sort by'))}">
        ${option('popular', t('Most popular'), store.sort)}${option('new', t('New'), store.sort)}${option('updated', t('Updated'), store.sort)}
        ${option('tested', t('Tested by players'), store.sort)}${option('name', t('Name'), store.sort)}</select></div>
      <div class="mod-views mod-looks" role="group" aria-label="${esc(t('View'))}">${looks().map(([look, label, icon]) =>
        `<button type="button" id="mods-look-${look}" data-action="mods-look" data-look="${look}" aria-pressed="${look === currentLook(store)}" aria-label="${esc(label)}" title="${esc(label)}">${icon}<span>${esc(label)}</span></button>`).join('')}</div>
    </div>
    <div id="mod-results">${renderResults(store, context)}</div>
    ${sitesLine(store.catalog, store.loading)}
  </div>`
}

function renderPage(mod: Listing, { catalog, text, jobs }: Store, context: Context): string {
  const label = kinds().find(([kind]) => kind === mod.kind)?.[1] ?? ''
  const mine = context.list?.packages?.find(item => item.id === mod.id)
  const name = (id: string) => catalog?.mods.find(item => item.id === id)?.name ?? id
  const date = (value: string) => value ? new Date(day(value) + 'T12:00').toLocaleDateString(getLanguage(), { dateStyle: 'medium' }) : ''
  const row = (title: string, value: string) => value ? `<dt>${esc(title)}</dt><dd><bdi>${esc(value)}</bdi></dd>` : ''
  const block = (title: string, body: string) => body ? `<section><h2>${esc(title)}</h2><div class="mod-prose" dir="auto">${markdown(body)}</div></section>` : ''
  const words = typeof text === 'object' ? text : undefined
  const size = mod.size ? new Intl.NumberFormat(getLanguage(), { style: 'unit', unit: 'megabyte', maximumFractionDigits: 1 }).format(mod.size / 1e6) : ''
  return `<div class="mods-page mod-page">
    <div class="mod-bar"><button type="button" class="btn" id="mods-back" data-action="mods-back">${icons.arrowRight}${esc(t('Back'))}</button></div>
    <div class="mod-page-top">
      ${picture(mod.name, mod.images[0])}
      <div class="mod-page-text">
        <h1><bdi>${esc(mod.name)}</bdi></h1>
        <p>${esc([mod.author, label].filter(Boolean).join(' · '))}</p>
        <p dir="auto">${esc(mod.about)}</p>
        <div class="mod-buttons">
          ${addButton(mod, context.list, jobs, context.busy, context.updates, true)}
          ${mine ? `<button type="button" class="btn" id="mods-remove-page" data-action="mods-remove" data-id="${esc(mod.id)}" ${context.busy ? 'disabled' : ''}>${icons.trash}${esc(t('Remove'))}</button>` : ''}
          ${mod.ready || context.updates.has(mod.id) || has(context.list, mod.id) ? `<button type="button" class="btn" id="mods-visit-page" data-action="mods-visit" data-id="${esc(mod.id)}">${esc(t('Open its page'))}</button>` : ''}
          ${mod.repo && mod.site !== 'github' ? `<button type="button" class="btn" id="mods-repo-page" data-action="mods-visit" data-repo="1" data-id="${esc(mod.id)}">${esc(t('Repository'))}</button>` : ''}
        </div>
        ${mod.ready ? '' : `<p class="mod-hint">${esc(t('Cider cannot add this one by itself. Its page says how.'))}</p>`}
      </div>
    </div>
    ${mod.images.length > 1 ? `<div class="mod-shelf-row mod-gallery">${mod.images.slice(1).map(url => picture(mod.name, url)).join('')}</div>` : ''}
    <div class="mod-page-body">
      <div>
        ${words ? block(t('About this mod'), words.about) + block(t('How to use it'), words.usage) + block(t('What changed'), words.changes)
          : `<p class="mod-hint">${esc(typeof text === 'string' ? t(text) : t('Checking…'))}</p>`}
      </div>
      <dl class="mod-facts">
        ${row(t('Listed on'), mod.sites.map(id => SITES[id] ?? id).join(', '))}
        ${row(t('Newest version'), mod.version)}${row(t('Your version'), mine?.version ?? '')}
        ${row(t('Updated'), date(mod.updated))}${row(t('Download size'), size)}
        ${row(t('Downloads'), mod.downloads ? kilo(mod.downloads) : '')}${row(t('Stars'), mod.stars ? kilo(mod.stars) : '')}
        ${row(t('Needs'), mod.needs.map(name).join(', '))}${row(t('Keys'), mod.keys.join(', '))}
        ${row(t('Tested by players'), mod.tested.all ? t('{0} of {1} testers say it works', mod.tested.yes, mod.tested.all) : t('Unknown'))}
        ${row(t('Works with Cider'), t('Unknown'))}
        <dd class="mod-hint">${esc(t('PortWatch’s testers play on other versions of the project Cider comes from. Nobody has reported results for Cider itself.'))}</dd>
      </dl>
    </div>
  </div>`
}
