<template>
  <section class="quality" :aria-busy="busy">
    <div class="line">
      <span>{{ pt ? 'Compare os vínculos de cada release antes de corrigir.' : 'Review each release before correcting its links.' }}</span><Button
        size="small"
        severity="secondary"
        icon="pi pi-refresh"
        :label="pt ? 'Atualizar' : 'Refresh'"
        :disabled="busy"
        @click="load"
      />
    </div>
    <div class="line">
      <Button
        v-for="(label, key) in filters"
        :key="key"
        size="small"
        :outlined="filter !== key"
        :aria-pressed="filter === key"
        :label="label + ' · ' + rows.filter((r) => matches(r, key)).length"
        @click="chooseFilter(key)"
      />
    </div>
    <div class="line">
      <InputText
        v-model="search"
        type="search"
        :placeholder="pt ? 'Buscar por nome ou ID' : 'Search by name or ID'"
        :aria-label="pt ? 'Buscar releases' : 'Search releases'"
        @input="page = 0"
      />
      <Button
        size="small"
        text
        :label="(pt ? 'Histórico' : 'History') + ' (' + history.length + ')'"
        icon="pi pi-history"
        @click="log = !log"
        :aria-expanded="log"
      />
    </div>
    <Message v-if="error" severity="error">{{ error }}</Message><Message v-if="notice" severity="success">{{ notice }}</Message>
    <section v-if="log" class="panel">
      <strong>{{ pt ? 'Últimas 100 operações' : 'Latest 100 actions' }}</strong>
      <p v-if="!history.length">{{ pt ? 'Nenhuma alteração registrada.' : 'No changes yet.' }}</p>
      <article v-for="h in history" :key="h.id">
        <div class="line">
          <b>#{{ h.id }} · NZB {{ h.release_id }} · {{ pt ? 'Operador' : 'Staff' }} #{{ h.actor_id }}</b
          ><small>{{ new Date(h.created_at).toLocaleString(locale) }}</small>
          <span v-if="h.reversed_id">{{ pt ? 'Reversão de' : 'Reverted' }} #{{ h.reversed_id }}</span>
          <Button
            v-else-if="history.find((x) => x.release_id === h.release_id)?.id === h.id"
            size="small"
            outlined
            :disabled="busy"
            :label="pt ? 'Desfazer' : 'Undo'"
            @click="undo(h)"
          />
        </div>
        <small v-for="d in diff(h.previous, h.proposed)" :key="d">{{ d }}</small>
      </article>
    </section>
    <p v-if="!visible.length && !busy">{{ pt ? 'Nenhum release neste filtro.' : 'No releases for this filter.' }}</p>
    <article v-for="r in visible.slice(page * 10, page * 10 + 10)" :key="r.id" class="panel">
      <div class="line">
        <strong>#{{ r.id }} · {{ r.name }}</strong>
        <Button size="small" severity="secondary" :disabled="busy" :label="pt ? 'Revisar' : 'Review'" @click="select(r.id)" />
      </div>
      <div class="tags">
        <span v-for="i in r.issues" :key="i">{{ filters[i] }}</span>
      </div>
      <small
        >AniDB {{ r.anidb ?? '—' }} · AniList {{ r.anilist ?? '—' }} · MAL {{ r.mal ?? '—' }} · {{ pt ? 'Título' : 'Title' }} #{{ r.group ?? '—' }} · S{{
          r.season ?? '—'
        }}
        E{{ r.episode ?? '—' }}</small
      >
      <template v-if="selected === r.id">
        <div class="line">
          <InputText
            v-model="hint"
            :disabled="busy"
            :aria-label="pt ? 'Identificador opcional' : 'Optional identifier'"
            :placeholder="pt ? 'ID opcional · anilist:145064' : 'Optional ID · anilist:145064'"
            @input="preview = null"
          />
          <Button :loading="busy" size="small" :label="pt ? 'Simular' : 'Preview'" @click="simulate" />
        </div>
        <div v-if="preview" aria-live="polite">
          <b>{{ preview.title }} · {{ t('nzb.anime_review.' + preview.confidence) }}</b>
          <p v-if="preview.options.length">AniDB · {{ preview.options.join(', ') }}</p>
          <p v-if="!changes.length">{{ pt ? 'Sem alteração segura. Confira a temporada e os IDs.' : 'No safe change. Check season and IDs.' }}</p>
          <template v-else
            ><p v-for="d in changes" :key="d">{{ d }}</p>
            <Button :disabled="busy" size="small" :label="pt ? 'Aplicar correção' : 'Apply correction'" @click="apply"
          /></template></div
      ></template>
    </article>
    <div v-if="visible.length > 10" class="line">
      <Button icon="pi pi-angle-left" :aria-label="pt ? 'Anterior' : 'Previous'" :disabled="!page" @click="page--" />{{ page + 1 }} /
      {{ Math.ceil(visible.length / 10)
      }}<Button icon="pi pi-angle-right" :aria-label="pt ? 'Próxima' : 'Next'" :disabled="(page + 1) * 10 >= visible.length" @click="page++" />
    </div>
  </section>
</template>
<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import Button from 'primevue/button'
import Message from 'primevue/message'
import InputText from 'primevue/inputtext'
import {
  loadAnimeQuality,
  previewAnimeCorrection,
  saveAnimeCorrection,
  type QualityRow as Row,
  type QualityEvent as EventRow,
  type QualityPreview as Preview,
} from '@/services/api/nzbService'
import { useConfirmAction } from '@/composables/useConfirmAction'
type Snapshot = Record<string, string | number | null>
const { t, locale } = useI18n()
const pt = computed(() => locale.value.startsWith('pt'))
const filters = computed<Record<string, string>>(() =>
  pt.value
    ? {
        all: 'Total',
        mixed: 'IDs misturados',
        episode: 'Episódio',
        season: 'Temporada',
        missing: 'IDs incompletos',
        unlinked: 'Sem vínculo',
        metadata: 'Sem ficha',
        entry: 'Outra entrada',
      }
    : {
        all: 'Total',
        mixed: 'Mixed IDs',
        episode: 'Episode',
        season: 'Season',
        missing: 'Missing IDs',
        unlinked: 'Unlinked',
        metadata: 'Missing metadata',
        entry: 'Different entry',
      },
)
const rows = ref<Row[]>([]),
  history = ref<EventRow[]>([]),
  preview = ref<Preview | null>(null)
const filter = ref('all'),
  search = ref(''),
  selected = ref(0),
  hint = ref(''),
  busy = ref(false),
  error = ref(''),
  notice = ref(''),
  log = ref(false),
  page = ref(0)
const confirmAction = useConfirmAction()

function chooseFilter(key: string) {
  filter.value = key
  page.value = 0
}
function matches(r: Row, key: string) {
  return key === 'all' || r.issues.includes(key)
}
const visible = computed(() =>
  rows.value.filter(
    (r) => matches(r, filter.value) && [r.name, r.id, r.anidb, r.anilist, r.mal].join(' ').toLowerCase().includes(search.value.trim().toLowerCase()),
  ),
)
function diff(a: Snapshot, b: Snapshot) {
  return Object.keys(b)
    .filter((k) => a[k] !== b[k])
    .map((k) => [t('nzb.anime_review.' + k), a[k] ?? '—', '→', b[k] ?? '—'].join(' '))
}
const changes = computed(() => (preview.value ? diff(preview.value.before, preview.value.after) : []))
function select(id: number) {
  selected.value = id
  preview.value = null
  hint.value = ''
  error.value = ''
  notice.value = ''
}
function failed() {
  error.value = pt.value ? 'Não foi possível concluir. Atualize a lista e confira os IDs.' : 'Unable to complete. Refresh and verify IDs.'
}
function load() {
  busy.value = true
  select(0)
  page.value = 0
  return loadAnimeQuality()
    .then(({ data }) => {
      rows.value = data.data.items
      history.value = data.data.history
    })
    .catch(failed)
    .finally(() => {
      busy.value = false
    })
}
function simulate() {
  busy.value = true
  error.value = ''
  preview.value = null
  previewAnimeCorrection(selected.value, hint.value)
    .then(({ data }) => {
      preview.value = data.data
    })
    .catch(failed)
    .finally(() => {
      busy.value = false
    })
}
function save(body: object) {
  busy.value = true
  error.value = ''
  saveAnimeCorrection(body)
    .then(() => load())
    .then(() => {
      notice.value = pt.value ? 'Alteração registrada no histórico.' : 'Change recorded.'
    })
    .catch(failed)
    .finally(() => {
      busy.value = false
    })
}
function apply() {
  if (!preview.value) return
  const body = { id: selected.value, hint: hint.value, before: preview.value.before, after: preview.value.after }
  confirmAction((pt.value ? 'Corrigir NZB #' : 'Correct NZB #') + body.id, () => save(body))
}
function undo(h: EventRow) {
  confirmAction((pt.value ? 'Desfazer alteração #' : 'Undo change #') + h.id, () => save({ id: h.release_id, undo: h.id }))
}
onMounted(load)
</script>
<style scoped>
.quality,
.panel,
article {
  display: grid;
  gap: 1rem;
  min-width: 0;
  grid-template-columns: minmax(0, 1fr);
  overflow-wrap: anywhere;
}
.panel {
  padding: 1rem;
  border: 1px solid var(--color-border);
  border-radius: 0.5rem;
  background: var(--color-background-inset);
}
.line,
.tags {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.line > strong,
.line > span {
  flex: 1 1 14rem;
}
.line > input {
  min-width: 0;
  flex: 1 1 14rem;
}
.tags:empty {
  display: none;
}
.tags span,
b {
  color: var(--color-secondary);
}
.tags span {
  border: 1px solid var(--color-border);
  padding: 0.25rem 0.5rem;
  border-radius: 0.5rem;
}
small {
  color: var(--p-text-muted-color);
}
strong {
  color: var(--color-primary);
}
</style>
