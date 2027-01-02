import { expect, it } from 'vitest'
import { mount, RouterLinkStub } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import pt from '@/i18n/pt-BR.json'
import NotFoundView from '../NotFoundView.vue'
it('shows a static Portuguese 404 with both recovery destinations', () => {
  const w = mount(NotFoundView, {
    global: { plugins: [createI18n({ legacy: false, locale: 'pt-BR', messages: { 'pt-BR': pt } })], stubs: { RouterLink: RouterLinkStub } },
  })
  expect(w.get('h1').text()).toBe(pt.page_titles.NotFound)
  expect(w.text()).toContain('404')
  expect(w.find('.pi-spinner').exists()).toBe(false)
  expect(w.findAllComponents(RouterLinkStub).map((link) => link.props('to'))).toEqual(['/', '/anime'])
  w.unmount()
})
