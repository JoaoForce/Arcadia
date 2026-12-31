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
