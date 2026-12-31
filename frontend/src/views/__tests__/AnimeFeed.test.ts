import { vi } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import HomeView from '../HomeView.vue'
import CalendarView from '../CalendarView.vue'
vi.mock('@/stores/notifications', () => ({ useNotificationsStore: () => ({ announcements: 0 }) }))
const get = vi.hoisted(() => vi.fn())
vi.mock('@/services/api/api', () => ({ default: { get } }))
vi.mock('@/services/api-schema', () => ({ searchTorrentRequests: () => Promise.resolve({ results: [] }) }))
vi.mock('@/services/helpers', () => ({ bytesToReadable: String }))
vi.mock('@/services/api/nzbService', () => ({
  listAnimeWatchlist: () => Promise.resolve([]),
  searchNzbReleases: () => Promise.resolve({ items: [] }),
  upsertAnimeWatchlist: () => Promise.reject(new Error('offline')),
}))
const global = { plugins: [createI18n({ legacy: false, locale: 'pt-BR' })], stubs: { RouterLink: { template: '<a><slot/></a>' } } }
import { expect, test } from 'vitest'
import { matchesAnime, shiftDay, localDay } from '@/services/animeFeed'
test('BRT midnight and week boundaries', () => {
  expect(localDay(new Date('2026-01-01T02:59:00Z'))).toBe('2025-12-31')
  expect(shiftDay('2025-12-31', 7)).toBe('2026-01-07')
})
test('no substring or conflicting AniList match', () => {
  const w = { title: 'Naruto', anilist_id: '1' }
  expect(matchesAnime(w, 'Naruto SD', null)).toBe(false)
  expect(matchesAnime(w, 'Naruto', '2')).toBe(false)
  expect(matchesAnime(w, 'Alternative', '1')).toBe(true)
})

test('Home uses catalog data and keeps the alert off on failure', async () => {
  get.mockResolvedValueOnce({ data: { data: [{ id: 1, key: 'tg-1', title: 'Aquarela', banner: 'banner', resolutions: [], nzbCount: 3 }] } })
  const page = mount(HomeView, { global })
  await flushPromises()
  expect(page.get('h1').text()).toBe('Aquarela')
  await page.get('button[aria-pressed]').trigger('click')
  await flushPromises()
  expect(page.get('button[aria-pressed]').attributes('aria-pressed')).toBe('false')
  expect(page.get('[role=alert]').text()).toContain('salvar')
  page.unmount()
})
test('Calendar requests a different date next week and never invents episodes', async () => {
  get.mockResolvedValue({ data: { data: [] } })
  const page = mount(CalendarView, { global })
  await flushPromises()
  const day = get.mock.calls.at(-1)?.[1].params.day
  await page.get('button[aria-label="Próxima semana"]').trigger('click')
  await flushPromises()
  expect(get.mock.calls.at(-1)?.[1].params.day).toBe(shiftDay(day, 7))
  expect(page.findAll('.slot')).toHaveLength(0)
  page.unmount()
})

test('unavailable broadcast provider leaves local calendar usable', async () => {
  get.mockResolvedValue({ data: { data: [] } })
  const page = mount(CalendarView, { global })
  await flushPromises()
  get.mockResolvedValueOnce({ data: { data: null } })
  await page.get('.week button:nth-child(2)').trigger('click')
  await flushPromises()
  expect(page.find('[role=alert]').exists()).toBe(true)
  await page.get('.week button:first-child').trigger('click')
  await flushPromises()
  expect(page.text()).toContain('Nenhuma indexação')
  page.unmount()
})
