import type { CatalogCardEntry as Card } from './animeFeed'

export function highlights(cards: Card[]) {
  const eligible = cards.filter((c) => c.banner && c.nzbCount)
  const pinned = eligible.filter((c) => c.position).sort((a, b) => Number(a.position) - Number(b.position))
  const score = (c: Card) =>
    Number(c.hasPack) * 4 + Number(!!c.cover) * 2 + Math.log2(1 + c.nzbCount) + Math.min(2, c.resolutions.length) + Math.min(2, c.popularity)
  return (pinned.length ? pinned : eligible.sort((a, b) => score(b) - score(a))).slice(0, 5)
}

export function recommendations(cards: Card[], following: Card[]) {
  const known = new Set(following.map((c) => c.key))
  const weights = new Map<string, number>()
  for (const item of following) for (const tag of new Set(item.tags)) weights.set(tag, (weights.get(tag) ?? 0) + 1)
  return cards
    .filter((c) => c.nzbCount && !known.has(c.key))
    .map((card) => {
      const matches = (card.tags ?? []).filter((tag) => weights.has(tag)).sort((a, b) => Number(weights.get(b)) - Number(weights.get(a)))
      const similar = card.formatLabel && following.some((c) => c.formatLabel === card.formatLabel && c.hasPack === card.hasPack)
      const score = matches.reduce((sum, tag) => sum + Number(weights.get(tag)), 0)
      return { card, score, reason: matches.slice(0, 2).join(' · ') || card.formatLabel }
    })
    .filter((x) => x.score)
    .sort((a, b) => b.score - a.score || b.card.popularity - a.card.popularity)
    .slice(0, 12)
}

export function criteria(value: string): string[] {
  if (!value) return []
  if (value.startsWith('[')) {
    try {
      const parsed = JSON.parse(value)
      if (Array.isArray(parsed) && parsed.every((x) => typeof x === 'string')) return parsed
    } catch {
      /* Legacy release group */
    }
  }
  return [value]
}
export function fits(options: string[], selected: string[]) {
  return selected.every((x) => options.includes(x))
}
