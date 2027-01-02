import { mount, flushPromises } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { createI18n } from 'vue-i18n'
import PrimeVue from 'primevue/config'
import pt from '@/i18n/pt-BR.json'
import UserCommentsList from '../community/UserCommentsList.vue'
vi.mock('@/main', () => ({ showToast: vi.fn() }))
vi.mock('@/stores/user', () => ({ useUserStore: () => ({ id: 5 }) }))
vi.mock('vue-router', () => ({ useRoute: () => ({ query: {} }), useRouter: () => ({}) }))
vi.mock('@/services/helpers', () => ({ routeValue: String }))
vi.mock('../community/GeneralComment.vue', () => ({ commentSkeletonHeight: '4rem' }))
vi.mock('../user/UsernameEnriched.vue', () => ({ default: {} }))
vi.mock('../PaginatedResults.vue', () => ({ default: {} }))
it('distinguishes loading, failed and empty user posts after a retry', async () => {
  const searchComments = vi.fn().mockRejectedValueOnce(new Error('offline')).mockResolvedValueOnce({ results: [], total_items: 0 })
  const w = mount(UserCommentsList, {
    props: { titleKey: 'posts', searchComments },
    global: { plugins: [PrimeVue, createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': pt } })] },
  })
  expect(w.get('[role=status]').attributes('aria-label')).toBe(pt.general.loading)
  await flushPromises()
  expect(w.get('[role=alert]').text()).toContain(pt.general.list_failed)
  await w.get('button').trigger('click')
  await flushPromises()
  expect(w.get('[role=status]').text()).toContain(pt.general.empty_posts)
  expect(searchComments).toHaveBeenCalledTimes(2)
  w.unmount()
})
