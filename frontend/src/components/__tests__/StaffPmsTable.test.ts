import { mount, flushPromises } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { createI18n } from 'vue-i18n'
import PrimeVue from 'primevue/config'
import Tooltip from 'primevue/tooltip'
import pt from '@/i18n/pt-BR.json'
import StaffPmsTable from '../staff_pm/StaffPmsTable.vue'
const list = vi.hoisted(() => vi.fn())
vi.mock('@/services/api-schema', () => ({ listStaffPMs: list, OrderByDirection: { Asc: 'asc' } }))
vi.mock('@/stores/user', () => ({ useUserStore: () => ({ id: 5 }) }))
vi.mock('@/stores/notifications', () => ({ useNotificationsStore: () => ({}) }))
vi.mock('@/composables/useSortQuery', () => ({ useSortQuery: () => ({}) }))
vi.mock('../user/UsernameEnriched.vue', () => ({ default: {} }))
it('displays a retry instead of an empty inbox when loading support requests fails', async () => {
  list.mockRejectedValueOnce(new Error('offline')).mockResolvedValueOnce([])
  const w = mount(StaffPmsTable, {
    global: { directives: { tooltip: Tooltip }, plugins: [PrimeVue, createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': pt } })] },
  })
  await flushPromises()
  expect(w.get('[role=alert]').text()).toContain(pt.general.list_failed)
  expect(w.text()).not.toContain(pt.stats.no_data)
  await w.get('[role=alert] button').trigger('click')
  await flushPromises()
  expect(w.text()).toContain(pt.stats.no_data)
  expect(list).toHaveBeenCalledTimes(2)
  w.unmount()
})
