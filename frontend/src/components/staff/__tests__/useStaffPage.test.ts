import { defineComponent, ref } from 'vue'
import { mount, flushPromises } from '@vue/test-utils'
import { it, expect, vi } from 'vitest'
import { useStaffPage } from '../useStaffPage'
const get = vi.hoisted(() => vi.fn())
vi.mock('@/services/animeFeed', () => ({ getStaffPage: get }))
const Component = defineComponent({
  setup() {
    const rows = ref<number[]>([])
    return {
      rows,
      ...useStaffPage(
        'badges',
        rows,
        () => null,
        () => false,
      ),
    }
  },
  template: '<div/>',
})
const response = (total: number, items: number[]) => ({ data: { data: { total, items } } })
it('ignores stale responses when switching staff pages', async () => {
  let finish!: (value: ReturnType<typeof response>) => void
  const late = new Promise<ReturnType<typeof response>>((resolve) => {
    finish = resolve
  })
  get.mockReturnValueOnce(late).mockResolvedValueOnce(response(21, [21]))
  const w = mount(Component)
  w.vm.page({ first: 20 })
  await flushPromises()
  expect(get).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 20, kind: 'badges' }))
  finish(response(21, [1]))
  await flushPromises()
  expect(w.vm.rows).toEqual([21])
  w.unmount()
})
it('returns to the last existing page after a deletion', async () => {
  get
    .mockResolvedValueOnce(response(41, [1]))
    .mockResolvedValueOnce(response(40, []))
    .mockResolvedValueOnce(response(40, [21]))
  const w = mount(Component)
  await flushPromises()
  w.vm.page({ first: 40 })
  await flushPromises()
  expect(w.vm.first).toBe(20)
  expect(w.vm.rows).toEqual([21])
  w.unmount()
})
