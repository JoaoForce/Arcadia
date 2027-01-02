import type { CatalogCardEntry as Card } from './animeFeed'

export function highlights(cards: Card[]) {
  const eligible = cards.filter((c) => c.banner && c.nzbCount)
  const pinned = eligible.filter((c) => c.position).sort((a, b) => Number(a.position) - Number(b.position))
  const score = (c: Card) =>
    Number(c.hasPack) * 4 + Number(!!c.cover) * 2 + Math.log2(1 + c.nzbCount) + Math.min(2, c.resolutions.length) + Math.min(2, c.popularity)
  return (pinned.length ? pinned : eligible.sort((a, b) => score(b) - score(a))).slice(0, 5)
}

export function genres(tags: string[] = []) {
  return tags
    .filter((tag) => !['anime', 'tv'].includes(tag.trim().toLowerCase()))
    .map(
      (tag) =>
        new Map([
          ['acao', 'Ação'],
          ['ficcao', 'Ficção'],
          ['comedia', 'Comédia'],
          ['misterio', 'Mistério'],
        ]).get(tag) ?? tag.charAt(0).toUpperCase() + tag.slice(1),
    )
}
export function recommendations(cards: Card[], following: Card[]) {
  const known = new Set(following.map((c) => c.key))
  const weights = new Map<string, number>()
  for (const item of following) for (const tag of new Set(genres(item.tags))) weights.set(tag, (weights.get(tag) ?? 0) + 1)
  return cards
    .filter((c) => c.nzbCount && !known.has(c.key))
    .map((card) => {
      const matches = genres(card.tags)
        .filter((tag) => weights.has(tag))
        .sort((a, b) => Number(weights.get(b)) - Number(weights.get(a)))
      const similar = card.formatLabel && following.some((c) => c.formatLabel === card.formatLabel && c.hasPack === card.hasPack)
      const score = matches.reduce((sum, tag) => sum + Number(weights.get(tag)), similar ? 0.25 : 0)
      return { card, score, reason: matches.slice(0, 2).join(' · ') || card.formatLabel }
    })
    .filter((x) => x.score)
    .sort((a, b) => b.score - a.score || b.card.popularity - a.card.popularity)
    .slice(0, 12)
}

export function canonical(value: string) {
  return value
    .replace(/^blu-?ray$/i, 'Blu-ray')
    .replace(/^H\.?265$/i, 'HEVC')
    .replace(/^H\.?264$/i, 'AVC')
}
export function criteria(value: string): string[] {
  if (!value) return []
  if (value.startsWith('[')) {
    try {
      const parsed = JSON.parse(value)
      if (Array.isArray(parsed) && parsed.every((x) => typeof x === 'string')) return parsed.map(canonical)
    } catch {
      /* Legacy release group */
    }
  }
  return [canonical(value)]
}
export function fits(options: string[], selected: string[]) {
  return selected.every((x) => options.includes(x))
}

export function decodeRules(value: string): string[][] {
  if (value.startsWith('[[')) {
    try {
      const parsed: unknown = JSON.parse(value)
      if (Array.isArray(parsed) && parsed.length <= 4 && parsed.every((row) => Array.isArray(row) && row.length > 0 && row.every((v) => typeof v === 'string')))
        return parsed.map((row) => row.map(canonical))
    } catch {
      /* Keep a legacy string as a single condition. */
    }
  }
  return [criteria(value)]
}
export function encodeRules(rules: string[][]) {
  if (rules.length === 1) return rules[0].length ? JSON.stringify(rules[0]) : ''
  return JSON.stringify(rules)
}

export function rankEpisodes<T extends { id: number; season?: number | null; special_kind?: string | null }>(
  episodes: { number: number; releases: T[] }[],
  rules: string[][],
  traits: (release: T) => string[],
) {
  const chosen = new Map<string, { id: number; rank: number }>()
  for (const episode of episodes)
    for (const release of episode.releases) {
      const key = [release.season ?? 1, release.special_kind, episode.number].join('/')
      const options = traits(release)
      const rank = rules.findIndex((rule) => fits(options, rule))
      if (rank >= 0 && rank < (chosen.get(key)?.rank ?? Infinity)) chosen.set(key, { id: release.id, rank })
    }
  return [...chosen.values()]
}

export function extendCatalog(first: Card[], next: (offset: number) => Promise<Card[]>, cancelled: () => boolean, progress?: (cards: Card[]) => void) {
  const unique = new Map<string, Card>()
  function consume(rows: Card[], offset: number): Promise<Card[]> {
    const previous = unique.size
    for (const card of rows) if (!unique.has(card.key)) unique.set(card.key, card)
    if (rows.length === 500 && unique.size === previous) throw new Error('Repeated catalog page')
    if (rows.length < 500 || cancelled()) return Promise.resolve(Array.from(unique.values()))
    if (offset && (offset === 500 || offset % 2000 === 0)) progress?.(Array.from(unique.values()))
    const start = offset + rows.length
    return next(start).then((page) => consume(page, start))
  }
  return consume(first, 0)
}
