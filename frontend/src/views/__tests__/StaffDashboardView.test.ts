import { getNzbStats, searchNzbReleases } from '@/services/api/nzbService'
import { it, expect, vi } from 'vitest'
import { shallowMount } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import { staffDashboardTabs } from '@/services/staffDashboard'
import pt from '@/i18n/pt-BR.json'
import StaffDashboardView from '../StaffDashboardView.vue'

const session = vi.hoisted(() => ({ permissions: Array<string>(), tab: '' }))
// Exercise route selection and authorization without launching the panels' own API calls.
vi.mock('@/services/staffDashboard', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/services/staffDashboard')>()
  return {
    ...actual,
    visibleStaffDashboardTabs: (permissions: Parameters<typeof actual.visibleStaffDashboardTabs>[0]) =>
      actual.visibleStaffDashboardTabs(permissions).map((tab) => ({ ...tab, component: { name: tab.value, template: '<section/>' } })),
  }
})
vi.mock('@/stores/user', () => ({ useUserStore: () => session }))
vi.mock('@/main', () => ({ showToast: vi.fn() }))
vi.mock('@/composables/useConfirmAction', () => ({ useConfirmAction: () => vi.fn() }))
vi.mock('@/services/helpers', () => ({ routeValue: (v: string) => v, formatNumber: String, bytesToReadable: String }))
vi.mock('vue-router', () => ({
  RouterLink: { name: 'RouterLink', template: '<a><slot/></a>' },
  useRouter: () => ({ currentRoute: { value: { query: { tab: session.tab } } } }),
}))
vi.mock('@/services/api/nzbService', () => ({ getNzbStats: vi.fn(async () => null), searchNzbReleases: vi.fn(async () => ({ items: [], total: 0 })) }))

const routes = ['nzbModeration', ...staffDashboardTabs.map((t) => t.value)]
it.each(routes)('selects the authorized Portuguese panel for %s', (tab) => {
  session.permissions = import.meta.env.VITE_TEST_STAFF_PERMISSIONS?.split(',') ?? ['moderate_nzb', ...staffDashboardTabs.flatMap((t) => t.permissions)]
  session.tab = tab
  const wrapper = shallowMount(StaffDashboardView, { global: { plugins: [createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': pt } })] } })
  expect(wrapper.findAll('nav button')).toHaveLength(17)
  const active = wrapper.get('nav button[aria-current=page]')
  expect(
    wrapper
      .findAll('nav button')
      .map((b) => b.element)
      .indexOf(active.element),
  ).toBe(routes.indexOf(tab))
  const title = wrapper.get('.staff-content-card h2').text()
  expect(title).not.toMatch(/torrent|staff\.|_/i)
  expect(title.length).toBeGreaterThan(2)
  if (tab !== 'nzbModeration') expect(title).toBe(active.text())
  else expect(title).toContain('NZB')
  return wrapper
    .get('input.panel-search')
    .setValue('zzzzzz')
    .then(() => {
      expect(wrapper.findAll('nav button')).toHaveLength(0)
      expect(wrapper.get('.staff-content-card h2').text()).toBe(title)
      wrapper.unmount()
    })
})

it.each(routes)('denies direct access to %s without loading administrative data', (tab) => {
  session.permissions = []
  session.tab = tab
  vi.clearAllMocks()
  const wrapper = shallowMount(StaffDashboardView, { global: { plugins: [createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': pt } })] } })
  expect(wrapper.get('h1').text()).toBe('Acesso restrito')
  expect(wrapper.find('nav').exists()).toBe(false)
  expect(wrapper.find('.staff-content-card').exists()).toBe(false)
  expect(wrapper.get('router-link-stub').attributes('to')).toBe('/anime')
  expect(getNzbStats).not.toHaveBeenCalled()
  expect(searchNzbReleases).not.toHaveBeenCalled()
  wrapper.unmount()
})
