import { describe, expect, it, vi, beforeEach } from 'vitest'
import { categoryLabel, NEWZNAB_CATEGORIES } from '../nzbService'

vi.mock('../api', () => ({
  default: {
    get: vi.fn(),
    post: vi.fn(),
    delete: vi.fn(),
  },
}))

describe('nzbService', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('exposes Anime 5070 category and formats known/unknown category labels', () => {
    expect(NEWZNAB_CATEGORIES.some((c) => c.id === 5070 && c.label === 'TV > Anime')).toBe(true)
    expect(categoryLabel(5070)).toBe('TV > Anime')
    expect(categoryLabel(2045)).toBe('Movies > UHD')
    expect(categoryLabel(9999)).toBe('Category 9999')
  })
})
