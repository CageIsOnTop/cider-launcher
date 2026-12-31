import { esc } from './ui'

/** `<F7>` and `<your name>` are words of the author, not HTML. So is `<E>`, unlike `<b>`. */
const TAG = /<\/?(?:a|abbr|article|aside|audio|b|big|blockquote|br|button|caption|center|cite|code|col|colgroup|dd|del|details|dfn|div|dl|dt|em|embed|figcaption|figure|font|footer|form|g|h[1-6]|header|hr|i|iframe|img|input|ins|kbd|label|li|link|main|mark|meta|nav|object|ol|p|path|picture|pre|q|s|samp|script|section|small|source|span|strike|strong|style|sub|summary|sup|svg|table|tbody|td|tfoot|th|thead|time|tr|track|tt|u|ul|var|video|wbr)(?:[\s/][^<>\n]*)?>/gi

/** The parts of Markdown that authors use to describe a mod. Pictures, tables' borders and
 * HTML are left out, and links keep their words only, so nothing here can lead anywhere. */
export function markdown(source: string): string {
  const inline = (text: string) => esc(text)
    .replace(/`([^`]+)`/g, '<code>$1</code>')
    .replace(/(\*\*|__)(?=\S)(.+?)\1/g, '<strong>$2</strong>')
    .replace(/(^|[\s(])[*_](?=\S)([^*_]+?)[*_](?=$|[\s.,;:!?)])/g, '$1<em>$2</em>')
  const text = source.replaceAll('\r', '').slice(0, 24_000)
    .replace(/<!--[\s\S]*?(-->|$)/g, '')
    .replace(TAG, tag => /^<(?:[A-Z]|DEL|INS)>$/.test(tag) ? tag : '')
    .replace(/<(https?:\/\/[^<>\s]+)>/gi, '$1')
    .replace(/!\[[^\]\n]*\](\([^)\n]*\)|\[[^\]\n]*\])/g, '')
    .replace(/\[([^\]\n]*)\](\([^)\n]*\)|\[[^\]\n]*\])/g, '$1')
    .replace(/&nbsp;/g, ' ')
  const out: string[] = []
  let list: string[] = []
  /** The number a list of steps begins with, or nothing for points. */
  let first: number | undefined
  let paragraph: string[] = []
  let code: string[] | undefined
  const flush = () => {
    if (paragraph.length) out.push(`<p>${inline(paragraph.join(' '))}</p>`)
    if (list.length) {
      const items = list.map(item => `<li>${inline(item)}</li>`).join('')
      out.push(first === undefined ? `<ul>${items}</ul>` : `<ol${first === 1 ? '' : ` start="${first}"`}>${items}</ol>`)
    }
    paragraph = []
    list = []
  }
  for (const line of text.split('\n')) {
    if (/^\s*(```|~~~)/.test(line)) {
      if (code) out.push(`<pre dir="ltr">${esc(code.join('\n'))}</pre>`)
      else flush()
      code = code ? undefined : []
      continue
    }
    if (code) { code.push(line); continue }
    const trimmed = line.trim().replace(/^>\s?(\[![A-Z]+\])?/, '').trim()
    const heading = /^#{1,6}\s+(.+?)\s*#*$/.exec(trimmed)
    const item = /^(?:[-*+]|(\d{1,9})[.)])\s+(?:\[[ xX]\]\s+)?(.+)$/.exec(trimmed)
    if (heading) { flush(); out.push(`<h4>${inline(heading[1])}</h4>`) }
    else if (item) {
      const number = item[1] === undefined ? undefined : Number(item[1])
      if (paragraph.length || list.length && (number === undefined) !== (first === undefined)) flush()
      if (!list.length) first = number
      list.push(item[2])
    }
    else if (!trimmed || /^([-*_=]\s*){3,}$/.test(trimmed)) flush()
    else if (trimmed.startsWith('|')) {
      flush()
      const cells = trimmed.split('|').map(cell => cell.trim()).filter(Boolean)
      if (!cells.every(cell => /^:?-+:?$/.test(cell))) out.push(`<p>${cells.map(inline).join(' · ')}</p>`)
    }
    else if (list.length && /^\s/.test(line)) list[list.length - 1] += ' ' + trimmed
    else { if (list.length) flush(); paragraph.push(trimmed) }
  }
  if (code?.length) out.push(`<pre dir="ltr">${esc(code.join('\n'))}</pre>`)
  flush()
  return out.join('')
}
