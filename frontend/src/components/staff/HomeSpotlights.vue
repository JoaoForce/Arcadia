<script setup lang="ts">
import { computed, ref, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { getCards, saveSpotlights, type CatalogCardEntry } from '@/services/animeFeed'
const { locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const options = ref<CatalogCardEntry[]>([])
const selected = ref<number[]>([])
const saved = ref<number[]>([])
const loading = ref(false),
  saving = ref(false),
  failed = ref(false),
  notice = ref(''),
  q = ref('')
const byId = computed(() => new Map(options.value.map((c) => [c.titleGroupId, c])))
const results = computed(() =>
  options.value
    .filter(
      (c) =>
        c.titleGroupId &&
        c.banner &&
        c.nzbCount &&
        !selected.value.includes(c.titleGroupId) &&
        [c.title, ...(c.aliases ?? [])].some((n) => n.toLowerCase().includes(q.value.trim().toLowerCase())),
    )
    .slice(0, 8),
)
const dirty = computed(() => selected.value.join() !== saved.value.join())
function load() {
  loading.value = true
  failed.value = false
  const all: CatalogCardEntry[] = []
  function next(offset: number): Promise<void> {
    return getCards(offset).then((rows) => {
      all.push(...rows)
      if (rows.length === 500) return next(offset + 500)
      options.value = all
      saved.value = all.flatMap((c) => (c.position && c.titleGroupId ? [c.titleGroupId] : []))
      selected.value = [...saved.value]
    })
  }
  return next(0)
    .catch(() => {
      failed.value = true
    })
    .finally(() => {
      loading.value = false
    })
}
function move(i: number, step: number) {
  const item = selected.value.splice(i, 1)
  if (step) selected.value.splice(i + step, 0, ...item)
  notice.value = ''
}
function add(id: number | null) {
  if (id) selected.value.push(id)
  notice.value = ''
}
function undo() {
  selected.value = [...saved.value]
  notice.value = ''
}
function save() {
  saving.value = true
  notice.value = ''
  saveSpotlights(selected.value)
    .then((ids) => {
      saved.value = ids
      notice.value = pt.value ? 'Destaques publicados.' : 'Published.'
    })
    .catch(() => {
      notice.value = pt.value ? 'Não foi possível publicar. Confira as capas e tente novamente.' : 'Could not publish. Check banners and retry.'
    })
    .finally(() => {
      saving.value = false
    })
}
onMounted(load)
</script>
<template>
  <section class="picks">
    <h3>{{ pt ? 'Destaques da página inicial' : 'Home spotlights' }}</h3>
    <p>
      {{
        pt
          ? 'Escolha até cinco animes com banner e NZB aprovado. Sem seleção, a Home usa os lançamentos recentes.'
          : 'Choose up to five anime with banners and approved NZBs. Leave empty for automatic picks.'
      }}
    </p>
    <p v-if="loading" role="status">{{ pt ? 'Carregando…' : 'Loading…' }}</p>
    <button v-else-if="failed" class="staff-create" @click="load">{{ pt ? 'Tentar novamente' : 'Retry' }}</button>
    <fieldset v-else :disabled="saving">
      <div v-for="(id, i) in selected" :key="id" class="pick">
        <img v-if="byId.get(id)?.banner" :src="byId.get(id)?.banner || undefined" alt="" />
        <strong>{{ i + 1 }}. {{ byId.get(id)?.title }}</strong>
        <button :aria-label="(pt ? 'Subir ' : 'Move up ') + byId.get(id)?.title" :disabled="i === 0" @click="move(i, -1)">↑</button>
        <button :aria-label="(pt ? 'Descer ' : 'Move down ') + byId.get(id)?.title" :disabled="i === selected.length - 1" @click="move(i, 1)">↓</button>
        <button :aria-label="(pt ? 'Remover ' : 'Remove ') + byId.get(id)?.title" @click="move(i, 0)">×</button>
      </div>
      <template v-if="selected.length < 5">
        <input
          type="search"
          :aria-label="pt ? 'Buscar destaque' : 'Search spotlights'"
          v-model="q"
          :placeholder="pt ? 'Buscar anime por nome ou apelido' : 'Search by title or alias'"
        />
        <div class="choices">
          <button
            v-for="c in results"
            :key="c.key"
            @click="add(c.titleGroupId)"
          >
            + {{ c.title }}
          </button>
        </div>
        <p v-if="!results.length">{{ pt ? 'Nenhum título elegível encontrado.' : 'No eligible titles.' }}</p>
      </template>
      <div class="choices">
        <button class="publish" :disabled="!dirty" @click="save">{{ pt ? 'Publicar destaques' : 'Publish' }} ({{ selected.length }}/5)</button>
        <button
          v-if="dirty"
          @click="undo"
        >
          {{ pt ? 'Desfazer' : 'Undo' }}
        </button>
        <RouterLink to="/">{{ pt ? 'Abrir início' : 'Open home' }} ↗</RouterLink>
      </div>
      <p role="status">{{ notice }}</p>
    </fieldset>
  </section>
</template>
<style scoped>
.picks {
  border-bottom: 1px solid var(--color-border);
  margin-bottom: 1.5rem;
}
fieldset {
  min-width: 0;
  border: 0;
  padding: 0;
}
.pick,
.choices {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 1rem;
  flex-wrap: wrap;
}
.pick img {
  width: 7rem;
  aspect-ratio: 3/1;
  object-fit: cover;
  border-radius: 0.4rem;
}
strong {
  flex: 1;
  overflow-wrap: anywhere;
}
button,
input {
  font: inherit;
  color: inherit;
  background: var(--color-background-primary);
  border: 1px solid var(--color-border);
  padding: 0.5rem 0.75rem;
  border-radius: 0.5rem;
}
button {
  cursor: pointer;
  overflow-wrap: anywhere;
}
button:disabled {
  opacity: 0.5;
  cursor: default;
}
button:hover:not(:disabled) {
  border-color: var(--color-primary);
}
input {
  width: 100%;
  margin-bottom: 1rem;
}
.publish {
  background: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-weight: 700;
}
@media (width < 576px) {
  .pick img {
    width: 100%;
  }
}
</style>
