import { mount } from '@vue/test-utils'
import { it, expect, vi } from 'vitest'
import PrimeVue from 'primevue/config'
import LoadingImage from '../LoadingImage.vue'
vi.mock('@/services/helpers', () => ({ mediumImageUrl: (url: string) => url, referrerPolicy: () => 'no-referrer' }))
it.each([true, false])('recovers after an image failure and a page change (plain %s)', async (noPreview) => {
  const w = mount(LoadingImage, { props: { noPreview, imageLink: '/broken.jpg', fallback: '/fallback.svg', alt: 'Capa' }, global: { plugins: [PrimeVue] } })
  await w.get('img').trigger('error')
  expect(w.get('img').attributes('src')).toBe('/fallback.svg')
  expect(w.get('.loading-image').classes()).not.toContain('loading')
  await w.get('img').trigger('error')
  expect(w.text()).toContain('Capa')
  await w.setProps({ imageLink: '/other.jpg' })
  expect(w.get('.loading-image').classes()).toContain('loading')
  await w.get('img').trigger('load')
  expect(w.get('.loading-image').classes()).not.toContain('loading')
  w.unmount()
})
