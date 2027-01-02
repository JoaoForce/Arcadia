import { it, expect } from 'vitest'
import { criteria, fits, recommendations, highlights } from '../discovery'
import type { CatalogCardEntry } from '../animeFeed'
const card = (key: string, tags: string[], position?: number): CatalogCardEntry => ({
  key,
  tags,
  position,
  nzbCount: 1,
  banner: 'art',
  resolutions: [],
  popularity: 0,
  latest: null,
  hasPack: false,
  titleGroupId: null,
  title: key,
  cover: null,
  year: null,
  href: '/',
  formatLabel: '',
  hasDualAudio: false,
  hasPtBrAudio: false,
  hasPtBrSubs: false,
  hasEngSubs: false,
  anilistId: null,
})
it('requires every trait and reads legacy choices', () => {
  expect(criteria('1080p')).toEqual(['1080p'])
  expect(fits(['1080p'], criteria('["1080p","Dual"]'))).toBe(false)
  expect(fits(['Dual', '1080p'], ['1080p', 'Dual'])).toBe(true)
})
it('respects editorial order', () => expect(highlights([card('a', [], 2), card('b', [], 1)])[0].key).toBe('b'))
it('excludes followed and unrelated titles', () => {
  const a = card('a', ['Drama'])
  expect(recommendations([a, card('b', ['Drama']), card('c', [])], [a]).map((x) => x.card.key)).toEqual(['b'])
})

it('ignores universal tags but can explain a format match', () => {
  const a = card('a', ['anime'])
  const b = card('b', ['anime'])
  expect(recommendations([b], [a])).toEqual([])
  a.formatLabel = b.formatLabel = 'TV'
  expect(recommendations([b], [a])[0].reason).toBe('TV')
})

import { decodeRules, encodeRules, rankEpisodes, extendCatalog } from '../discovery'
import { searchable } from '../../components/staff/tableSearch'
it('prefers a matching primary before a newer alternative and separates seasons', () => {
  const main = { id: 1, season: 1, tags: ['1080p', 'Dual'] }
  const alt = { id: 2, season: 1, tags: ['720p'] }
  const rules = [['1080p', 'Dual'], ['720p']]
  expect(decodeRules(encodeRules(rules))).toEqual(rules)
  expect(decodeRules('H.265')).toEqual([['HEVC']])
  expect(rankEpisodes([{ number: 1, releases: [alt, main, { ...alt, id: 3, season: 2 }] }], rules, (r) => r.tags)).toEqual([
    { id: 1, rank: 0 },
    { id: 3, rank: 1 },
  ])
})
it('deduplicates across pages and prevents a repeated page loop', async () => {
  const page = Array.from({ length: 500 }, (_, i) => card(String(i), []))
  const all = await extendCatalog(
    page,
    async (offset) => [page[0], card(String(offset), [])],
    () => false,
  )
  expect(all).toHaveLength(501)
  await expect(
    extendCatalog(
      page,
      async () => page,
      () => false,
    ),
  ).rejects.toThrow()
})
it('matches accents and case in staff searches', () => expect(searchable(' Edição  ÁGIL ')).toBe('edicao  agil'))

it('publishes intermediate pages and stops fetching after leaving the Home', async () => {
  const batch = (offset: number) => Array.from({ length: 500 }, (_, i) => card(String(offset + i), []))
  const progress: number[] = []
  const rows = await extendCatalog(
    batch(0),
    async (offset) => batch(offset),
    () => progress.length > 0,
    (page) => progress.push(page.length),
  )
  expect(progress).toEqual([1000])
  expect(rows.length).toBe(1500)
})
