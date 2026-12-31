import { ref, watch, onUnmounted, type Ref } from 'vue'
import { getStaffPage } from '@/services/animeFeed'
export function useStaffPage<T>(kind: 'categories' | 'badges' | 'emojis', rows: Ref<T[]>, sort: () => string | null | undefined, descending: () => boolean) {
  const filter = ref('')
  const first = ref(0)
  const total = ref(0)
  const loading = ref(false)
  const failed = ref(false)
  let revision = 0
  let timer: ReturnType<typeof setTimeout> | undefined
  function load() {
    clearTimeout(timer)
    const id = ++revision
    loading.value = true
    failed.value = false
    return getStaffPage<T>({ kind, q: filter.value.trim(), offset: first.value, sort: sort() || 'sort_order', desc: descending() })
      .then(({ data }) => {
        if (id !== revision) return
        total.value = data.data.total
        if (first.value > 0 && first.value >= total.value) {
          first.value = Math.max(0, Math.floor((total.value - 1) / 20) * 20)
          void load()
          return
        }
        rows.value = data.data.items
      })
      .catch(() => {
        if (id === revision) {
          rows.value = []
          total.value = 0
          failed.value = true
        }
      })
      .finally(() => {
        if (id === revision) loading.value = false
      })
  }
  function page(e: { first: number }) {
    first.value = e.first
    void load()
  }
  watch([filter, sort, descending], () => {
    revision++
    loading.value = true
    first.value = 0
    clearTimeout(timer)
    timer = setTimeout(load, 220)
  })
  onUnmounted(() => {
    revision++
    clearTimeout(timer)
  })
  void load()
  return { filter, first, total, loading, failed, load, page }
}
