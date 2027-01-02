import { it, expect, vi } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createI18n } from 'vue-i18n'
import HomeSpotlights from '@/components/staff/HomeSpotlights.vue'
const save = vi.hoisted(() => vi.fn())
vi.mock('@/services/animeFeed', () => ({
  saveSpotlights: save,
  getCards: () =>
    Promise.resolve([
      { title: 'Original', key: '1', position: 1, titleGroupId: 2, nzbCount: 2, banner: 'a' },
      { title: 'Novo', key: '2', titleGroupId: 3, nzbCount: 1, banner: 'b' },
      { title: 'Oculto', titleGroupId: 4, nzbCount: 0, banner: 'c' },
    ]),
}))
it('keeps the order and draft after errors and publishes eligible titles only', () => {
  const w = mount(HomeSpotlights, { global: { plugins: [createI18n({ legacy: false, locale: 'pt-BR' })], stubs: { RouterLink: true } } })
  save.mockRejectedValueOnce(new Error('offline')).mockResolvedValueOnce([3, 2])
  return flushPromises()
    .then(() => {
      expect(w.text()).not.toContain('Oculto')
      return w.get('.choices button').trigger('click')
    })
    .then(() => w.get('[aria-label="Subir Novo"]').trigger('click'))
    .then(() => w.get('.publish').trigger('click'))
    .then(() => flushPromises())
    .then(() => {
      expect(save).toHaveBeenCalledWith([3, 2])
      expect(w.text()).toContain('Não foi possível')
      return w.get('.publish').trigger('click')
    })
    .then(() => flushPromises())
    .then(() => {
      expect(w.text()).toContain('publicados')
      w.unmount()
    })
})
