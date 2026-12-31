// Mods from a file have no picture. Draw one from the name, so each keeps its own.
const colours = [
  ['#3a1a78', '#f08a5a', '#ffd18a'], ['#123b46', '#5fae8e', '#ffe07a'], ['#1b1450', '#6a4fc0', '#ffd88a'],
  ['#4b1556', '#c2447e', '#ffd3e6'], ['#1a4a78', '#7fd0d8', '#fff0cf'], ['#16324f', '#3f7f99', '#d6f3ff'],
  ['#2b2a78', '#7f7bea', '#dcdcff'], ['#0f3550', '#d8946a', '#fff0cf'],
]
type Random = (limit: number) => number

const scenes: ((dark: string, light: string, next: Random) => string)[] = [
  // Sun over the sea
  (dark, light, next) => `<circle cx="${90 + next(140)}" cy="98" r="${40 + next(18)}" fill="${light}"/><path fill="${dark}" d="M0 124h320v56H0z"/>
    <g fill="${light}" opacity=".7"><rect x="112" y="134" width="96" height="5" rx="2"/><rect x="128" y="148" width="64" height="5" rx="2"/><rect x="142" y="162" width="36" height="5" rx="2"/></g>`,
  // Skyline
  (dark, light, next) => Array.from({ length: 8 }, (_, i) => {
    const height = 46 + next(84)
    return `<rect x="${i * 40}" y="${180 - height}" width="${34 + next(8)}" height="${height}" fill="${dark}"/>
      <rect x="${i * 40 + 9}" y="${192 - height}" width="6" height="8" fill="${light}"/><rect x="${i * 40 + 21}" y="${208 - height}" width="6" height="8" fill="${light}" opacity=".7"/>`
  }).join(''),
  // Hills and a road
  (dark, light, next) => `<path fill="${dark}" opacity=".6" d="M0 ${84 + next(20)}l${60 + next(30)}-44 70 40 70-48 130 60v88H0z"/>
    <path fill="${dark}" d="M136 96h48l110 84H26z"/><path fill="${light}" d="M157 101h6l2 13h-10zM154 122h12l3 20h-18zM149 153h22l4 27h-30z"/>`,
  // Sound
  (_, light, next) => `<g stroke="${light}" stroke-width="9" stroke-linecap="round">${Array.from({ length: 9 }, (_, i) => {
    const half = 12 + next(52)
    return `<path d="M${64 + i * 24} ${90 - half}v${half * 2}"/>`
  }).join('')}</g>`,
  // Waves
  (dark, light, next) => `<circle cx="${200 + next(70)}" cy="48" r="18" fill="${light}"/>${[92, 118, 144].map((y, i) =>
    `<path fill="${dark}" opacity="${0.45 + i * 0.25}" d="M${-next(40)} ${y}q40-${14 + next(12)} 90 0t90 0 90 0 90 0v90H-40z"/>`).join('')}`,
  // Peaks
  (dark, light, next) => `<path fill="${dark}" opacity=".6" d="M${120 + next(40)} 180l84-${100 + next(30)} 96 130z"/><path fill="${dark}" d="M-10 180L${70 + next(30)} 62l120 118z"/>
    <g fill="${light}"><circle cx="${190 + next(30)}" cy="34" r="3"/><circle cx="${250 + next(40)}" cy="22" r="4"/><circle cx="${30 + next(40)}" cy="28" r="3"/><circle cx="${120 + next(30)}" cy="20" r="2.5"/></g>`,
]

export function modArt(name: string): string {
  let seed = 2166136261
  for (const letter of name.toLowerCase()) seed = Math.imul(seed ^ letter.codePointAt(0)!, 16777619) >>> 0
  const id = 'mod-art-' + seed.toString(36)
  const next: Random = limit => {
    seed = Math.imul(seed ^ (seed >>> 15), 2246822519) >>> 0
    seed = (seed ^ (seed >>> 13)) >>> 0
    return seed % limit
  }
  const [dark, middle, light] = colours[next(colours.length)]
  const scene = scenes[next(scenes.length)](dark, light, next)
  return `<svg class="mod-art" viewBox="0 0 320 180" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
    <defs><linearGradient id="${id}" x2="0" y2="1"><stop stop-color="${dark}"/><stop offset="1" stop-color="${middle}"/></linearGradient></defs>
    <path fill="url(#${id})" d="M0 0h320v180H0z"/>${scene}</svg>`
}
