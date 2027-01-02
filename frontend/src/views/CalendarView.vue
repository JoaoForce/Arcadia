<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { brZone, localDay, shiftDay, getDay, getBroadcasts, type Broadcast, type DailyRelease } from '@/services/animeFeed'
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
const airing = ref(false),
  broadcasts = ref<Broadcast[]>([]),
  more = ref(false)
const outside = computed(() => Math.abs(Date.parse(selected.value + 'T03:00Z') - Date.now()) > 32 * 86400000)
let seq = 0
function load() {
  const n = ++seq
  busy.value = true
  failed.value = false
  rows.value = []
  broadcasts.value = []
  more.value = false
  if (airing.value) {
    if (outside.value) {
      busy.value = false
      return
    }
    return getBroadcasts(selected.value)
      .then((result) => {
        if (n !== seq) return
        if (!result) {
          failed.value = true
          return
        }
        broadcasts.value = result.rows
        more.value = result.more
      })
      .catch(() => {
        if (n === seq) failed.value = true
      })
      .finally(() => {
        if (n === seq) busy.value = false
      })
  }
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
watch([selected, airing], load, { immediate: true })
</script>
<template>
  <section class="agenda">
    <h1>{{ pt ? 'Calendário de lançamentos' : 'Release calendar' }}</h1>
    <div class="week">
      <button :aria-pressed="!airing" @click="airing = false">{{ pt ? 'NZBs indexados' : 'Indexed NZBs' }}</button>
      <button :aria-pressed="airing" @click="airing = true">{{ pt ? 'Exibições · AniList' : 'Broadcasts · AniList' }}</button>
    </div>
    <p v-if="airing">
      {{
        pt
          ? 'Programação do AniList em horário de Brasília. A exibição não garante disponibilidade em NZB.'
          : 'AniList broadcast times in Brasília. NZB availability may differ.'
      }}
    </p>
    <p v-else>{{ pt ? 'NZBs aprovados por data de inclusão · Horário de Brasília' : 'Approved NZBs by submission date · Brasília time' }}</p>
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
      <p v-else-if="airing && outside">{{ pt ? 'Escolha uma data até 31 dias antes ou depois de hoje.' : 'Select a date within 31 days.' }}</p>
      <p v-else-if="airing">
        {{
          more
            ? pt
              ? 'Primeiras 50 exibições antes dos filtros.'
              : 'First 50 broadcasts before filtering.'
            : broadcasts.length
              ? ''
              : pt
                ? 'Nenhum horário confirmado.'
                : 'No confirmed airings.'
        }}
      </p>
      <p v-else-if="!rows.length">{{ pt ? 'Nenhuma indexação neste dia.' : 'No NZBs for this date.' }}</p>
      <p v-if="rows.length > 500">{{ pt ? 'Exibindo as 500 inclusões mais recentes.' : 'Showing the latest 500.' }}</p>
    </div>
    <a
      class="slot"
      v-for="r in broadcasts"
      :key="r.mediaId + '-' + r.episode"
      :href="'https://anilist.co/anime/' + r.mediaId"
      target="_blank"
      rel="noopener noreferrer"
    >
      <time>{{ new Date(r.airingAt * 1000).toLocaleTimeString(locale, { timeZone: brZone, hour: '2-digit', minute: '2-digit' }) }}</time>
      <div class="art">
        <img
          v-if="r.media.bannerImage || r.media.coverImage?.large"
          :src="r.media.bannerImage || r.media.coverImage?.large || undefined"
          alt=""
          loading="lazy"
        />
      </div>
      <div>
        <strong>{{ r.media.title.english || r.media.title.romaji }}</strong>
        <p>{{ pt ? 'Episódio' : 'Episode' }} {{ r.episode }} · AniList</p>
      </div>
      <i class="pi pi-external-link"
    /></a>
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
