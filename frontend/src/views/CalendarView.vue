<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { brZone, localDay, shiftDay, getDay, type DailyRelease } from '@/services/animeFeed'
const { locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const selected = ref(localDay())
const monday = computed(() => shiftDay(selected.value, -((new Date(selected.value + 'T12:00Z').getUTCDay() + 6) % 7)))
const days = computed(() => Array.from({ length: 7 }, (_, i) => shiftDay(monday.value, i)))
const dateLabel = (day: string, options: Intl.DateTimeFormatOptions) =>
  new Date(day + 'T12:00Z').toLocaleDateString(locale.value, { ...options, timeZone: brZone })
const rows = ref<DailyRelease[]>([]),
  busy = ref(false),
  failed = ref(false)
let seq = 0
function load() {
  const n = ++seq
  busy.value = true
  failed.value = false
  rows.value = []
  return getDay(selected.value)
    .then((res) => {
      if (n === seq) rows.value = res
    })
    .catch(() => {
      if (n === seq) failed.value = true
    })
    .finally(() => {
      if (n === seq) busy.value = false
    })
}
watch(selected, load, { immediate: true })
</script>
<template>
  <section class="agenda">
    <h1>{{ pt ? 'Calendário de indexações' : 'Indexing calendar' }}</h1>
    <p>{{ pt ? 'NZBs aprovados por data de inclusão · Horário de Brasília' : 'Approved NZBs by submission date · Brasília time' }}</p>
    <div class="week">
      <button aria-label="Semana anterior" @click="selected = shiftDay(selected, -7)">←</button
      ><button @click="selected = localDay()">{{ pt ? 'Hoje' : 'Today' }}</button
      ><button aria-label="Próxima semana" @click="selected = shiftDay(selected, 7)">→</button>
      <strong>{{ dateLabel(selected, { dateStyle: 'long' }) }}</strong>
    </div>
    <div class="days">
      <button v-for="day in days" :key="day" :aria-pressed="day === selected" @click="selected = day">
        {{ dateLabel(day, { weekday: 'short', day: 'numeric' }) }}
      </button>
    </div>
    <div aria-live="polite">
      <p v-if="busy">{{ pt ? 'Consultando…' : 'Loading…' }}</p>
      <p v-else-if="failed" role="alert">
        {{ pt ? 'Calendário indisponível' : 'Calendar unavailable' }} <button @click="load">{{ pt ? 'Tentar novamente' : 'Retry' }}</button>
      </p>
      <p v-else-if="selected > localDay()">{{ pt ? 'Não há previsão de exibição confirmada.' : 'No confirmed broadcast schedule.' }}</p>
      <p v-else-if="!rows.length">{{ pt ? 'Nenhuma indexação neste dia.' : 'No NZBs for this date.' }}</p>
      <p v-if="rows.length > 500">{{ pt ? 'Exibindo as 500 inclusões mais recentes.' : 'Showing the latest 500.' }}</p>
    </div>
    <RouterLink class="slot" v-for="r in rows.slice(0, 500)" :key="r.id" :to="'/nzb/' + r.id">
      <time :datetime="r.created">{{ new Date(r.created).toLocaleTimeString(locale, { timeZone: brZone, hour: '2-digit', minute: '2-digit' }) }}</time>
      <div class="art">
        <img
          v-if="r.banner || r.cover"
          :src="r.banner || r.cover || undefined"
          loading="lazy"
          alt=""
          @error="($event.target as HTMLImageElement).hidden = true"
        />
      </div>
      <div>
        <strong>{{ r.title }}</strong>
        <p>
          {{
            [r.pack ? (pt ? 'Pacote' : 'Pack') : r.episode != null ? 'E' + String(r.episode).padStart(2, '0') : null, r.group, r.resolution]
              .filter(Boolean)
              .join(' · ')
          }}
        </p>
      </div>
      <i class="pi pi-angle-right"
    /></RouterLink>
  </section>
</template>
<style scoped>
.agenda {
  max-width: 78rem;
  margin: auto;
}
.week,
.days {
  display: flex;
  gap: 0.5rem;
  align-items: center;
  flex-wrap: wrap;
  margin: 1.5rem 0;
}
.week strong {
  margin-left: 0.5rem;
}
button {
  padding: 0.7rem 1rem;
  border: 1px solid var(--color-border);
  background: var(--color-background-secondary);
  color: inherit;
  border-radius: 0.6rem;
  cursor: pointer;
  font: inherit;
}
button[aria-pressed='true'] {
  background: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-weight: 700;
}
.days button {
  flex: 1;
  min-width: 5rem;
  white-space: nowrap;
}
.slot {
  display: grid;
  grid-template-columns: 5rem 32% minmax(0, 1fr) 1rem;
  align-items: center;
  gap: 1rem;
  padding: 1rem 0;
  border-top: 1px solid var(--color-border);
  overflow-wrap: anywhere;
}
time,
.slot p {
  color: var(--p-text-color);
  margin: 0.5rem 0;
}
.art {
  height: 5.6rem;
  background: var(--color-background-secondary);
  border-radius: 0.6rem;
  overflow: hidden;
}
img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
@media (width<576px) {
  .slot {
    grid-template-columns: 3.4rem 4rem minmax(0, 1fr) 1rem;
    gap: 0.5rem;
  }
  .art {
    height: 4rem;
  }
}
</style>
