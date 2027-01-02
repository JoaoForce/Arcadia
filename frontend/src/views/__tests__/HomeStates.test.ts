import { it, expect, vi } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import HomeView from '../HomeView.vue'
const { requests, list, cards } = vi.hoisted(() => ({ requests: vi.fn(), list: vi.fn(), cards: vi.fn() }))
vi.mock('@/services/api-schema', () => ({ searchTorrentRequests: requests }))
vi.mock('@/services/helpers', () => ({ bytesToReadable: String }))
vi.mock('@/stores/notifications', () => ({ useNotificationsStore: () => ({ announcements: 0 }) }))
vi.mock('@/services/animeFeed', () => ({ getCards: cards, matchesAnime: () => false }))
vi.mock('@/services/api/nzbService', () => ({ listAnimeWatchlist: list, searchNzbReleases: () => Promise.resolve({ items: [] }) }))
function render() {
  return mount(HomeView, { global: { plugins: [createI18n({ legacy: false, locale: 'pt-BR' })], stubs: { RouterLink: { template: '<a><slot /></a>' } } } })
}
it('guides a new user without inventing recommendations or reporting an empty pending request', async () => {
  cards.mockResolvedValueOnce([{ title: 'Frieren', key: '1', resolutions: [], nzbCount: 1, href: '/anime' }])
  list.mockResolvedValueOnce([])
  let finish!: () => void
  requests.mockReturnValueOnce(
    new Promise((resolve) => {
      finish = () => resolve({ results: [] })
    }),
  )
  const w = render()
  expect(w.text()).toContain('Carregando novidades')
  await flushPromises()
  expect(w.get('h1').text()).toBe('Frieren')
  expect(w.text()).toContain('Salve um anime')
  expect(w.text()).not.toContain('Para você')
  expect(w.text()).toContain('Carregando pedidos')
  expect(w.text()).not.toContain('Nenhum pedido')
  finish()
  await flushPromises()
  expect(w.text()).toContain('Nenhum pedido')
  w.unmount()
})
it('distinguishes a failed watchlist from an empty one and retries requests independently', async () => {
  cards.mockResolvedValueOnce([])
  list.mockRejectedValueOnce(new Error())
  requests.mockRejectedValueOnce(new Error()).mockResolvedValueOnce({ results: [] })
  const w = render()
  await flushPromises()
  expect(w.text()).toContain('Nenhum NZB aprovado')
  expect(w.text()).not.toContain('Salve um anime')
  expect(w.text()).toContain('consultar os alertas')
  expect(w.text()).toContain('Pedidos indisponíveis')
  await w.get('section [role="alert"] button').trigger('click')
  await flushPromises()
  expect(w.text()).toContain('Nenhum pedido')
  expect(w.text()).toContain('consultar os alertas')
  w.unmount()
})
