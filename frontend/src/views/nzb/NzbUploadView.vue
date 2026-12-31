<template>
  <div class="nzb-upload-page">
    <!-- TOP SCENIC ANIME BANNER (PRINT 2) -->
    <section class="upload-top-banner">
      <img :src="previewBanner" :alt="selectedAnimeTitle" fetchpriority="high" class="upload-top-banner-img" @error="onImgError" />
      <div class="upload-top-banner-overlay">
        <div class="banner-brand-lockup">
          <div class="banner-serif-title">{{ selectedAnimeTitle }}</div>
          <div v-if="selectedAnimeTagline" class="banner-tagline">— {{ selectedAnimeTagline }} —</div>
        </div>
      </div>
    </section>

    <Message v-if="errorMsg" severity="error" class="mb-3">{{ errorMsg }}</Message>

    <div class="upload-main-grid">
      <!-- LEFT CARD: ENVIAR NZB FORM -->
      <section class="upload-form-card">
        <div class="upload-card-head">
          <div>
            <h1 class="upload-mint-heading">{{ pt ? 'Enviar NZB' : 'Upload NZB' }}</h1>
            <p class="upload-subtitle">
              {{ pt ? 'Publique um novo release de anime no Arcadia NZB.' : 'Publish a new curated anime NZB release on Arcadia NZB.' }}
            </p>
          </div>
          <button type="button" class="batch-toggle-btn" @click="mode = mode === 'single' ? 'batch' : 'single'">
            {{ mode === 'single' ? (pt ? 'Importação em lote' : 'Batch import') : pt ? 'Envio individual' : 'Single upload' }}
          </button>
        </div>

        <hr class="upload-divider" />

        <!-- SINGLE UPLOAD (PRINT 2) -->
        <form v-if="mode === 'single'" class="upload-form" @submit.prevent="submitSingle">
          <input id="single-file-input" ref="fileInputRef" type="file" accept=".nzb,.gz" class="sr-only-input" @change="onSingleFileChange" />

          <div
            class="nzb-dropzone"
            :class="{ 'is-dragging': isDragging, 'has-file': Boolean(singleFile) }"
            role="button"
            tabindex="0"
            :aria-label="pt ? 'Arraste seu arquivo .nzb aqui ou clique para selecionar' : 'Drag your .nzb file here or click to select'"
            @click="openFilePicker"
            @keydown.enter.prevent="openFilePicker"
            @keydown.space.prevent="openFilePicker"
            @dragover.prevent="isDragging = true"
            @dragleave.prevent="isDragging = false"
            @drop.prevent="onDropFile"
          >
            <i class="pi pi-cloud-upload dropzone-cloud-icon" aria-hidden="true" />
            <div class="dropzone-prompt">
              {{ pt ? 'Arraste seu arquivo .nzb aqui' : 'Drag your .nzb file here' }}
            </div>

            <div v-if="singleFile" class="selected-file-pill" @click.stop="openFilePicker">
              <div class="file-pill-left">
                <i class="pi pi-file file-doc-icon" aria-hidden="true" />
                <div class="file-pill-meta">
                  <div class="file-pill-name">{{ singleFile.name }}</div>
                  <div class="file-pill-size">{{ formatFileSizePt(singleFile.size) }}</div>
                </div>
              </div>
              <span
                class="file-check-circle"
                :class="{ 'is-invalid': !fileValidated }"
                :title="fileValidated ? (pt ? 'Arquivo validado' : 'File validated') : pt ? 'Formato inválido' : 'Invalid format'"
              >
                <i :class="fileValidated ? 'pi pi-check' : 'pi pi-exclamation-triangle'" />
              </span>
            </div>
          </div>

          <div class="mal-import-box">
            <label for="mal-quick-input" class="field-label">
              {{
                pt
                  ? 'Resolver metadados e nome (AniDB, AniList, MyAnimeList ou arquivo .nzb)'
                  : 'Resolve metadata & title (AniDB, AniList, MyAnimeList, or .nzb name)'
              }}
            </label>
            <div class="mal-import-row">
              <InputText
                id="mal-quick-input"
                v-model="malQuickInput"
                @input="resetCatalogSelection"
                :placeholder="
                  pt
                    ? 'https://anidb.net/anime/17861, anilist.co, myanimelist.net ou nome .nzb'
                    : 'https://anidb.net/anime/17861, anilist.co, myanimelist.net, or .nzb filename'
                "
                class="flex-1"
                @keydown.enter.prevent="onQuickImportMal"
              />
              <Button
                type="button"
                size="small"
                icon="pi pi-download"
                :loading="malImporting"
                :label="pt ? 'Consultar' : 'Look up'"
                @click="onQuickImportMal"
              />
            </div>
            <div v-if="resolvedAnimeMeta" class="mal-imported-strip mt-2">
              <strong>{{ resolvedAnimeMeta.canonical_title }} · {{ t('nzb.anime_review.' + resolvedAnimeMeta.confidence) }}</strong>
              <Button
                v-if="trusted(resolvedAnimeMeta) && !resolvedAnimeMeta.title_group_id"
                type="button"
                size="small"
                :disabled="malImporting"
                :label="pt ? 'Confirmar importação' : 'Confirm import'"
                @click="resolveInput(true)"
              />
              <template v-if="!trusted(resolvedAnimeMeta)"
                ><span>{{ pt ? 'Confira a temporada e escolha um ID.' : 'Verify season and select an ID.' }}</span>
                <Button
                  v-for="id in resolvedAnimeMeta.candidate_anidb_ids"
                  :key="id"
                  type="button"
                  outlined
                  size="small"
                  :label="'AniDB #' + id"
                  @click="chooseCandidate(id)"
              /></template>
              <span v-if="resolvedAnimeMeta.mal_score !== null" class="mal-imported-badge"> ★ {{ resolvedAnimeMeta.mal_score.toFixed(2) }} MAL </span>
              <span v-if="resolvedAnimeMeta.anidb_score !== null" class="mal-imported-badge"> ★ {{ resolvedAnimeMeta.anidb_score.toFixed(2) }} AniDB </span>
              <span v-if="resolvedAnimeMeta.ids.anidb_id" class="provider-id-chip">AniDB #{{ resolvedAnimeMeta.ids.anidb_id }}</span>
              <span v-if="resolvedAnimeMeta.ids.anilist_id" class="provider-id-chip">AniList #{{ resolvedAnimeMeta.ids.anilist_id }}</span>
              <span v-if="resolvedAnimeMeta.ids.mal_id" class="provider-id-chip">MAL #{{ resolvedAnimeMeta.ids.mal_id }}</span>
              <span class="provider-id-chip">{{ resolvedAnimeMeta.format_kind }}</span>
              <span v-if="resolvedAnimeMeta.aliases.length > 0" class="text-xs opacity-80">
                {{ pt ? 'Aliases:' : 'Aliases:' }} {{ resolvedAnimeMeta.aliases.slice(0, 3).join(' · ') }}
              </span>
            </div>
          </div>

          <div class="fields-row-anime">
            <div class="field-col">
              <label for="sel-anime" class="field-label">Anime</label>
              <Select
                id="sel-anime"
                v-model="selectedTitleGroupId"
                :options="animeOptions"
                option-label="label"
                option-value="value"
                class="w-full"
                @change="onAnimeChanged"
              />
            </div>
            <div class="field-col">
              <label for="sel-season" class="field-label">{{ pt ? 'Temporada' : 'Season' }}</label>
              <Select id="sel-season" v-model="meta.season" :options="seasonOptions" option-label="label" option-value="value" class="w-full" />
            </div>
            <div class="field-col">
              <label for="sel-episode" class="field-label">{{ pt ? 'Episódio' : 'Episode' }}</label>
              <Select id="sel-episode" v-model="meta.episode" :options="episodeOptions" option-label="label" option-value="value" class="w-full" />
            </div>
          </div>

          <div class="fields-row-three">
            <div class="field-col">
              <label for="sel-source" class="field-label">{{ pt ? 'Fonte' : 'Source' }}</label>
              <Select id="sel-source" v-model="meta.source" :options="sourceOptions" class="w-full" />
            </div>
            <div class="field-col">
              <label for="sel-res" class="field-label">{{ pt ? 'Resolução' : 'Resolution' }}</label>
              <Select id="sel-res" v-model="meta.resolution" :options="resolutionOptions" class="w-full" />
            </div>
            <div class="field-col">
              <label for="sel-codec" class="field-label">Codec</label>
              <Select id="sel-codec" v-model="meta.codec" :options="codecOptions" class="w-full" />
            </div>
          </div>

          <div class="fields-row-two">
            <div class="field-col">
              <label for="sel-audio" class="field-label">{{ pt ? 'Áudio' : 'Audio' }}</label>
              <Select id="sel-audio" v-model="meta.audio" :options="audioOptions" class="w-full" />
            </div>
            <div class="field-col">
              <label for="sel-subs" class="field-label">{{ pt ? 'Legenda' : 'Subtitles' }}</label>
              <Select id="sel-subs" v-model="meta.subtitles" :options="subtitleOptions" class="w-full" />
            </div>
          </div>

          <Accordion class="dense-accordion">
            <AccordionPanel value="adv">
              <AccordionHeader>
                {{
                  pt
                    ? 'Opções avançadas (.NFO, categoria Newznab, IDs externos e novo título)'
                    : 'Advanced options (.NFO, Newznab category, external IDs & new title)'
                }}
              </AccordionHeader>
              <AccordionContent>
                <div class="flex flex-column gap-3 pt-2">
                  <div class="fields-row-two">
                    <div>
                      <label for="single-name" class="field-label">{{ t('nzb.release_name') }}</label>
                      <InputText id="single-name" v-model="single.release_name" :placeholder="computedReleaseName" class="w-full" />
                    </div>
                    <div>
                      <label for="single-cat" class="field-label">{{ t('nzb.category') }}</label>
                      <Select id="single-cat" v-model="single.category_id" :options="categoryOptions" option-label="label" option-value="id" class="w-full" />
                    </div>
                  </div>

                  <div>
                    <label for="single-nfo" class="field-label">{{ t('nzb.nfo_optional') }}</label>
                    <input id="single-nfo" type="file" accept=".nfo,.txt" @change="onSingleNfo" />
                  </div>

                  <div class="fields-row-two">
                    <div>
                      <label for="single-anidb" class="field-label">AniDB ID / URL</label>
                      <InputText id="single-anidb" v-model="single.anidb_id" placeholder="17861" class="w-full" />
                    </div>
                    <div>
                      <label for="single-anilist" class="field-label">AniList ID / URL</label>
                      <InputText id="single-anilist" v-model="single.anilist_id" placeholder="154587" class="w-full" />
                    </div>
                    <div>
                      <label for="single-mal" class="field-label">MyAnimeList ID / URL</label>
                      <InputText id="single-mal" v-model="single.mal_id" placeholder="60022" class="w-full" />
                    </div>
                    <div>
                      <label for="single-tmdb" class="field-label">TMDB ID / URL</label>
                      <InputText id="single-tmdb" v-model="single.tmdb_id" placeholder="tv/209867" class="w-full" />
                    </div>
                    <div>
                      <label for="single-tvdb" class="field-label">TVDB ID</label>
                      <InputText id="single-tvdb" v-model="single.tvdb_id" placeholder="424536" class="w-full" />
                    </div>
                    <div>
                      <label for="single-imdb" class="field-label">IMDb ID</label>
                      <InputText id="single-imdb" v-model="single.imdb_id" placeholder="tt22248376" class="w-full" />
                    </div>
                  </div>

                  <div v-if="uploadInfo">
                    <div class="flex align-items-center justify-content-between mb-2">
                      <span class="text-xs font-semibold">{{ t('nzb.catalog_link_optional') }}</span>
                      <Button
                        v-if="titleGroupStore.id !== 0"
                        type="button"
                        size="small"
                        severity="secondary"
                        text
                        icon="pi pi-times"
                        :label="t('nzb.clear_catalog_link')"
                        @click="resetCatalogSelection"
                      />
                    </div>
                    <Accordion :value="catalogAccordion">
                      <AccordionPanel value="tg" :disabled="tgLocked">
                        <AccordionHeader>
                          <div class="flex align-items-center">
                            <span>{{ t('title_group.title') }}</span>
                            <span v-if="titleGroupStore.id !== 0" class="ml-1 flex align-items-center">
                              : <TitleGroupSlimHeader class="ml-1" :titleGroup="titleGroupStore" :affiliatedArtists="[]" />
                            </span>
                          </div>
                        </AccordionHeader>
                        <AccordionContent>
                          <CreateOrSelectTitleGroup :uploadInfo="uploadInfo" @editionGroupDataFound="onEditionDataFound" @done="onTitleGroupDone" />
                        </AccordionContent>
                      </AccordionPanel>
                      <AccordionPanel value="eg" :disabled="!tgLocked || egLocked">
                        <AccordionHeader>
                          <span>
                            {{ t('torrent.edition') }}
                            <span v-if="selectedEdition" class="font-bold">: <EditionGroupSlug :editionGroup="selectedEdition" /></span>
                          </span>
                        </AccordionHeader>
                        <AccordionContent>
                          <CreateOrSelectEditionGroup ref="editionRef" @done="onEditionDone" />
                        </AccordionContent>
                      </AccordionPanel>
                    </Accordion>
                  </div>
                </div>
              </AccordionContent>
            </AccordionPanel>
          </Accordion>

          <div class="form-actions-row">
            <button type="button" class="btn-cancel-outline" @click="onCancel">
              {{ pt ? 'Cancelar' : 'Cancel' }}
            </button>
            <button type="submit" class="btn-publish-mint" :disabled="!singleFile || !fileValidated || malImporting || submitting">
              <i v-if="submitting" class="pi pi-spin pi-spinner" aria-hidden="true" />
              <span>{{ pt ? 'Publicar NZB' : 'Publish NZB' }}</span>
            </button>
          </div>
        </form>

        <!-- BATCH IMPORT MODE -->
        <form v-else class="upload-form" @submit.prevent="submitBatch">
          <div>
            <label for="batch-files" class="field-label">.nzb / .nzb.gz ({{ pt ? 'múltiplos arquivos' : 'multiple files' }})</label>
            <input id="batch-files" type="file" accept=".nzb,.gz" multiple required @change="onBatchFiles" />
          </div>
          <div>
            <label for="batch-cat" class="field-label">{{ t('nzb.category') }}</label>
            <Select id="batch-cat" v-model="batchCategory" :options="categoryOptions" option-label="label" option-value="id" class="w-full" />
          </div>
          <div class="form-actions-row">
            <button type="button" class="btn-cancel-outline" @click="mode = 'single'">
              {{ pt ? 'Voltar' : 'Back' }}
            </button>
            <button type="submit" class="btn-publish-mint" :disabled="batchFiles.length === 0 || submitting">
              <span>{{ t('nzb.batch_import') }}</span>
            </button>
          </div>

          <Message v-if="batchResult" severity="info" class="mt-3">
            Job #{{ batchResult.id }} — {{ batchResult.status }} ({{ batchResult.succeeded_items }} OK, {{ batchResult.duplicate_items }} duplicates,
            {{ batchResult.failed_items }} failed)
          </Message>
        </form>
      </section>

      <!-- RIGHT CARD: PRÉVIA (PRINT 2) -->
      <aside class="upload-preview-card">
        <div class="flex align-items-center justify-content-between gap-2 mb-3">
          <h2 class="preview-mint-heading m-0">{{ pt ? 'Prévia' : 'Preview' }}</h2>
          <span v-if="resolvedAnimeMeta?.mal_score != null" class="mal-preview-score"> ★ {{ resolvedAnimeMeta.mal_score.toFixed(2) }} MAL </span>
        </div>
        <div class="preview-poster-wrap">
          <img :src="previewPoster" :alt="selectedAnimeTitle" class="preview-poster-img" @error="onImgError" />
        </div>
        <div class="preview-release-title">{{ previewDisplayTitle }}</div>
        <div v-if="resolvedAnimeMeta" class="text-xs opacity-75 mt-1">
          <template v-if="resolvedAnimeMeta.ids.anidb_id">AniDB #{{ resolvedAnimeMeta.ids.anidb_id }} · </template>
          <template v-if="resolvedAnimeMeta.ids.anilist_id">AniList #{{ resolvedAnimeMeta.ids.anilist_id }} · </template>
          <template v-if="resolvedAnimeMeta.ids.mal_id">MAL #{{ resolvedAnimeMeta.ids.mal_id }} · </template>
          {{ resolvedAnimeMeta.format_kind }}
          <template v-if="resolvedAnimeMeta.studios.length > 0"> · {{ resolvedAnimeMeta.studios[0] }}</template>
        </div>
        <div class="preview-status-pill" :class="{ 'is-validated': Boolean(singleFile && fileValidated) }">
          <i :class="singleFile && fileValidated ? 'pi pi-check' : 'pi pi-info-circle'" aria-hidden="true" />
          <span>
            {{ singleFile && fileValidated ? (pt ? 'Arquivo validado' : 'File validated') : pt ? 'Selecione um arquivo .nzb' : 'Select an .nzb file' }}
          </span>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Accordion, AccordionContent, AccordionHeader, AccordionPanel, Button, InputText, Message, Select } from 'primevue'
import defaultCover from '@/assets/default_cover'
import CreateOrSelectTitleGroup from '@/components/title_group/CreateOrSelectTitleGroup.vue'
import CreateOrSelectEditionGroup from '@/components/edition_group/CreateOrSelectEditionGroup.vue'
import TitleGroupSlimHeader from '@/components/title_group/TitleGroupSlimHeader.vue'
import EditionGroupSlug from '@/components/edition_group/EditionGroupSlug.vue'
import { useTitleGroupStore } from '@/stores/titleGroup'
import { useEditionGroupStore } from '@/stores/editionGroup'
import {
  OrderByDirection,
  TorrentSearchOrderByColumn,
  getTitleGroup,
  getUploadInformation,
  searchTorrents,
  type EditionGroupInfoLite,
  type TitleGroup,
  type TitleGroupAndAssociatedData,
  type TitleGroupHierarchyLite,
  type TitleGroupLite,
  type UploadInformation,
  type UserCreatedEditionGroup,
} from '@/services/api-schema'
import {
  NEWZNAB_CATEGORIES,
  batchImportNzbs,
  resolveAnimeMetadata,
  uploadSingleNzb,
  type NzbImportJobRow,
  type ResolvedAnimeMetadata,
} from '@/services/api/nzbService'

const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')
const router = useRouter()
const route = useRoute()
const titleGroupStore = useTitleGroupStore()
const editionGroupStore = useEditionGroupStore()
const categoryOptions = [...NEWZNAB_CATEGORIES]

const mode = ref<'single' | 'batch'>('single')
const fileInputRef = ref<HTMLInputElement | null>(null)
const isDragging = ref(false)
const submitting = ref(false)
const errorMsg = ref('')
const singleFile = ref<File | null>(null)
const fileValidated = ref(false)
const singleNfo = ref<File | null>(null)
const batchFiles = ref<File[]>([])
const batchCategory = ref<number>(5070)
const batchResult = ref<NzbImportJobRow | null>(null)

const catalogTitles = ref<TitleGroupHierarchyLite[]>([])
const selectedTitleGroupId = ref<number>(0)
const hydratedSelectedTg = ref<TitleGroupAndAssociatedData | null>(null)

const uploadInfo = ref<UploadInformation>()
const catalogAccordion = ref<string>('')
const tgLocked = ref(false)
const egLocked = ref(false)
const selectedEdition = ref<EditionGroupInfoLite | null>(null)
const editionRef = ref<InstanceType<typeof CreateOrSelectEditionGroup>>()

const meta = reactive({
  season: '01',
  episode: '01',
  source: 'Blu-ray',
  resolution: '1080p',
  codec: 'HEVC',
  audio: 'Dual',
  subtitles: 'PT-BR',
})

const single = reactive({
  release_name: '',
  category_id: 5070,
  anidb_id: '',
  mal_id: '',
  anilist_id: '',
  tmdb_id: '',
  tvdb_id: '',
  imdb_id: '',
})

const malQuickInput = ref('')
const malImporting = ref(false)
const resolvedAnimeMeta = ref<ResolvedAnimeMetadata | null>(null)

function numberOption(options: { value: string; label: string }[], value: string) {
  if (!options.some((o) => o.value === value)) options.splice(options.length - 1, 0, { label: value, value })
  return value
}
const seasonOptions = reactive([
  { label: '01', value: '01' },
  { label: '02', value: '02' },
  { label: '03', value: '03' },
  { label: '04', value: '04' },
  { label: '05', value: '05' },
  { label: 'Batch / Filme', value: 'PACK' },
])

const episodeOptions = reactive([
  ...Array.from({ length: 28 }, (_, i) => {
    const code = String(i + 1).padStart(2, '0')
    return { label: code, value: code }
  }),
  { label: 'Temporada completa', value: 'ALL' },
])

const sourceOptions = ['Blu-ray', 'WEB-DL', 'WEBRip', 'HDTV']
const resolutionOptions = ['1080p', '2160p', '720p', '480p']
const codecOptions = ['HEVC', 'AVC', 'AV1']
const audioOptions = ['Dual', 'Japonês', 'PT-BR', 'Multi', 'Inglês']
const subtitleOptions = ['PT-BR', 'Multi (PT-BR/ENG)', 'Inglês', 'Sem legenda']

function onImgError(e: Event) {
  if (e.target instanceof HTMLImageElement && e.target.src !== defaultCover) {
    e.target.src = defaultCover
  }
}

function cleanShortTitle(raw: string): string {
  return raw.split(/\s+[—–-]\s+/)[0].trim() || raw
}

const animeOptions = computed(() => {
  const opts = catalogTitles.value.map((tg) => ({
    label: cleanShortTitle(tg.name),
    value: tg.id,
  }))
  return [...opts, { label: pt.value ? 'Outro título (sem vínculo)' : 'Other (unlinked)', value: 0 }]
})

const activeLiteTg = computed(() => catalogTitles.value.find((tg) => tg.id === selectedTitleGroupId.value) ?? null)

const selectedAnimeTitle = computed(() => {
  if (hydratedSelectedTg.value && hydratedSelectedTg.value.title_group.id === selectedTitleGroupId.value) {
    return cleanShortTitle(hydratedSelectedTg.value.title_group.name)
  }
  if (resolvedAnimeMeta.value && (selectedTitleGroupId.value === 0 || resolvedAnimeMeta.value.title_group_id === selectedTitleGroupId.value)) {
    return cleanShortTitle(resolvedAnimeMeta.value.canonical_title)
  }
  if (activeLiteTg.value) return cleanShortTitle(activeLiteTg.value.name)
  if (titleGroupStore.id !== 0 && titleGroupStore.name) return cleanShortTitle(titleGroupStore.name)
  return pt.value ? 'Selecione um anime' : 'Select an anime'
})

const selectedAnimeTagline = computed(() => {
  const full = hydratedSelectedTg.value?.title_group
  if (full && full.id === selectedTitleGroupId.value && full.tagline) {
    return full.tagline
  }
  if (resolvedAnimeMeta.value?.display_title_pt) {
    return resolvedAnimeMeta.value.display_title_pt
  }

  return ''
})

const previewPoster = computed(() => {
  const full = hydratedSelectedTg.value?.title_group
  if (full && full.id === selectedTitleGroupId.value && full.covers[0]) return full.covers[0]
  if (resolvedAnimeMeta.value?.cover_url && (selectedTitleGroupId.value === 0 || resolvedAnimeMeta.value.title_group_id === selectedTitleGroupId.value)) {
    return resolvedAnimeMeta.value.cover_url
  }
  if (activeLiteTg.value?.covers[0]) return activeLiteTg.value.covers[0]
  return defaultCover
})

const previewBanner = computed(() => {
  const full = hydratedSelectedTg.value?.title_group
  if (full && full.id === selectedTitleGroupId.value && full.screenshots[0]) return full.screenshots[0]
  if (resolvedAnimeMeta.value?.banner_url && (selectedTitleGroupId.value === 0 || resolvedAnimeMeta.value.title_group_id === selectedTitleGroupId.value)) {
    return resolvedAnimeMeta.value.banner_url
  }
  return previewPoster.value
})

const originalName = computed(() => singleFile.value?.name.replace(/\.nzb(?:\.gz)?$/i, '') ?? '')
const hasAnime = computed(() => Boolean(selectedTitleGroupId.value || titleGroupStore.id || (resolvedAnimeMeta.value && trusted(resolvedAnimeMeta.value))))
const previewDisplayTitle = computed(() => {
  if (!hasAnime.value) return single.release_name.trim() || originalName.value || selectedAnimeTitle.value
  if (single.release_name.trim()) return single.release_name.trim()
  if (meta.season === 'PACK' || meta.episode === 'ALL') {
    return `${selectedAnimeTitle.value} (${meta.source} ${meta.resolution})`
  }
  return `${selectedAnimeTitle.value} S${meta.season}E${meta.episode}`
})

const computedReleaseName = computed(() => {
  if (!hasAnime.value || (meta.season === 'PACK' && originalName.value)) return originalName.value
  const slugTitle = selectedAnimeTitle.value.replace(/\s+/g, '.')
  const srcToken = meta.source === 'Blu-ray' ? 'BluRay' : meta.source
  const audioToken = meta.audio === 'Dual' ? 'Dual-Audio' : meta.audio === 'Multi' ? 'Multi-Audio' : 'JPN'
  const subToken = meta.subtitles.startsWith('PT-BR') ? 'PT-BR' : 'ENG'
  if (meta.season === 'PACK') return slugTitle
  if (meta.episode === 'ALL') {
    return `${slugTitle}.S${meta.season}.COMPLETE.${meta.resolution}.${srcToken}.${meta.codec}.${audioToken}.${subToken}-Arcadia`
  }
  return `${slugTitle}.S${meta.season}E${meta.episode}.${meta.resolution}.${srcToken}.${meta.codec}.${audioToken}.${subToken}-Arcadia`
})

function formatFileSizePt(bytes: number): string {
  if (bytes >= 1024 * 1024) {
    const mb = (bytes / (1024 * 1024)).toFixed(1)
    return `${pt.value ? mb.replace('.', ',') : mb} MB`
  }
  const kb = Math.max(1, Math.round(bytes / 1024))
  return `${kb} KB`
}

function openFilePicker() {
  fileInputRef.value?.click()
}

function inspectAndApplyFile(file: File | null) {
  if (singleFile.value && singleFile.value !== file) single.release_name = ''
  resetCatalogSelection()
  malQuickInput.value = ''
  meta.season = '01'
  meta.episode = '01'
  singleFile.value = file
  fileValidated.value = false
  if (!file) return

  // Infer metadata tokens from filename when present
  const fname = file.name
  const seMatch = fname.match(/S(\d{1,2})E(\d{1,5})(?!\d)/i)
  if (seMatch) {
    const s = seMatch[1].padStart(2, '0')
    const e = seMatch[2].padStart(2, '0')
    meta.season = numberOption(seasonOptions, s)
    meta.episode = numberOption(episodeOptions, e)
  }
  if (!seMatch && /(?:^|[ ._-])(?:batch|complete|pack)(?:[ ._-]|$)/i.test(fname)) {
    const season = fname.match(/(?:^|[ ._-])s(?:eason[ ._-]*)?(\d{1,2})(?!\d)/i)?.[1]
    if (season) meta.season = numberOption(seasonOptions, season.padStart(2, '0'))
    meta.episode = 'ALL'
  }
  if (/2160p|4k/i.test(fname)) meta.resolution = '2160p'
  else if (/1080p/i.test(fname)) meta.resolution = '1080p'
  else if (/720p/i.test(fname)) meta.resolution = '720p'

  if (/blu-?ray|bdrip|bdremux/i.test(fname)) meta.source = 'Blu-ray'
  else if (/web-?dl/i.test(fname)) meta.source = 'WEB-DL'
  else if (/webrip/i.test(fname)) meta.source = 'WEBRip'

  if (/hevc|x265|h\.?265/i.test(fname)) meta.codec = 'HEVC'
  else if (/avc|x264|h\.?264/i.test(fname)) meta.codec = 'AVC'
  else if (/av1/i.test(fname)) meta.codec = 'AV1'

  if (/dual/i.test(fname)) meta.audio = 'Dual'
  else if (/multi/i.test(fname)) meta.audio = 'Multi'

  if (single.category_id === 5070) {
    malQuickInput.value = fname
    onQuickImportMal()
  }

  // Validate header bytes (gzip 1f 8b or XML <nzb / <?xml / <!DOCTYPE)
  file
    .slice(0, 4096)
    .arrayBuffer()
    .then((buf) => {
      if (singleFile.value !== file) return
      const bytes = new Uint8Array(buf)
      const isGzip = bytes.length >= 2 && bytes[0] === 0x1f && bytes[1] === 0x8b
      if (isGzip) {
        fileValidated.value = true
        return
      }
      const headText = new TextDecoder('utf-8', { fatal: false }).decode(bytes)
      fileValidated.value = /<nzb[\s>]|<!DOCTYPE\s+nzb|<\?xml/i.test(headText)
    })
    .catch(() => {
      if (singleFile.value === file) fileValidated.value = false
    })
}

function onSingleFileChange(event: Event) {
  const input = event.target
  if (input instanceof HTMLInputElement) {
    inspectAndApplyFile(input.files?.[0] ?? null)
  }
}

function onDropFile(event: DragEvent) {
  isDragging.value = false
  const dropped = event.dataTransfer?.files?.[0] ?? null
  if (dropped) {
    inspectAndApplyFile(dropped)
  }
}

function onSingleNfo(event: Event) {
  const input = event.target
  if (input instanceof HTMLInputElement) {
    singleNfo.value = input.files?.[0] ?? null
  }
}

function onBatchFiles(event: Event) {
  const input = event.target
  if (input instanceof HTMLInputElement) {
    batchFiles.value = input.files ? Array.from(input.files) : []
  }
}

function hydrateTitleGroup(tgId: number) {
  const seq = lookupSeq
  if (tgId === 0) {
    hydratedSelectedTg.value = null
    titleGroupStore.$reset()
    editionGroupStore.$reset()
    return
  }
  getTitleGroup(tgId)
    .then((full) => {
      if (seq === lookupSeq && selectedTitleGroupId.value === tgId) {
        hydratedSelectedTg.value = full
        titleGroupStore.id = full.title_group.id
        titleGroupStore.name = full.title_group.name
        titleGroupStore.content_type = full.title_group.content_type
        titleGroupStore.original_release_date = full.title_group.original_release_date
        titleGroupStore.original_release_date_only_year_known = full.title_group.original_release_date_only_year_known
        titleGroupStore.edition_groups = full.edition_groups
      }
    })
    .catch(() => {})
}

function onAnimeChanged() {
  const id = selectedTitleGroupId.value
  resetCatalogSelection()
  selectedTitleGroupId.value = id
  malQuickInput.value = ''
  hydrateTitleGroup(id)
}
let lookupSeq = 0
function trusted(r: ResolvedAnimeMetadata) {
  return ['exact', 'high'].includes(r.confidence)
}
function chooseCandidate(id: number) {
  malQuickInput.value = 'anidb:' + id
  onQuickImportMal()
}

function applyResolvedAnimeToForm(resolved: ResolvedAnimeMetadata) {
  resolvedAnimeMeta.value = resolved
  if (!trusted(resolved)) return
  const seq = lookupSeq
  if (resolved.ids.anidb_id) single.anidb_id = resolved.ids.anidb_id
  if (resolved.ids.anilist_id) single.anilist_id = resolved.ids.anilist_id
  if (resolved.ids.mal_id) single.mal_id = resolved.ids.mal_id
  if (resolved.ids.tmdb_id) single.tmdb_id = resolved.ids.tmdb_id
  if (resolved.ids.tvdb_id) single.tvdb_id = resolved.ids.tvdb_id
  if (resolved.ids.imdb_id) single.imdb_id = resolved.ids.imdb_id

  if (resolved.parsed_season !== null) {
    const s = String(resolved.parsed_season).padStart(2, '0')
    meta.season = numberOption(seasonOptions, s)
  }
  if (resolved.parsed_episode !== null) {
    const e = String(resolved.parsed_episode).padStart(2, '0')
    meta.episode = numberOption(episodeOptions, e)
  }
  if (resolved.parsed_episode === null && /(?:^|[ ._-])(?:batch|complete|pack)(?:[ ._-]|$)/i.test(malQuickInput.value)) meta.episode = 'ALL'
  const fmtLow = resolved.format_kind.toLowerCase()
  if (fmtLow === 'especial' || fmtLow === 'special' || fmtLow === 'filme' || fmtLow === 'movie') {
    meta.season = 'PACK'
    if (resolved.parsed_episode === null) meta.episode = '01'
  }

  if (resolved.title_group_id) {
    selectedTitleGroupId.value = resolved.title_group_id
    getTitleGroup(resolved.title_group_id)
      .then((full) => {
        if (seq !== lookupSeq) return
        hydratedSelectedTg.value = full
        if (!catalogTitles.value.some((tg) => tg.id === full.title_group.id)) {
          searchTorrents({
            page: 1,
            page_size: 50,
            title_group_include_empty_groups: true,
            order_by_column: TorrentSearchOrderByColumn.TorrentCreatedAt,
            order_by_direction: OrderByDirection.Asc,
          })
            .then((res) => {
              catalogTitles.value = res.results
            })
            .catch(() => {})
        }
        titleGroupStore.id = full.title_group.id
        titleGroupStore.name = full.title_group.name
        titleGroupStore.content_type = full.title_group.content_type
        titleGroupStore.original_release_date = full.title_group.original_release_date
        titleGroupStore.original_release_date_only_year_known = full.title_group.original_release_date_only_year_known
        titleGroupStore.edition_groups = full.edition_groups
      })
      .catch(() => {})
  }
}

function onQuickImportMal() {
  resolveInput(false)
}
function resolveInput(write: boolean) {
  const raw = malQuickInput.value.trim()
  if (!raw || malImporting.value) return
  resetCatalogSelection()
  const seq = lookupSeq
  malImporting.value = true
  errorMsg.value = ''
  const query = /^\d+$/.test(raw) ? 'mal:' + raw : raw
  resolveAnimeMetadata(query, write)
    .then((r) => {
      if (seq === lookupSeq) applyResolvedAnimeToForm(r)
    })
    .catch(() => {
      if (seq === lookupSeq) errorMsg.value = pt.value ? 'Confira o nome ou informe um ID de anime.' : 'Check the name or enter an anime ID.'
    })
    .finally(() => {
      if (seq === lookupSeq) malImporting.value = false
    })
}

function onTitleGroupDone(tg?: TitleGroup | TitleGroupLite) {
  tgLocked.value = true
  catalogAccordion.value = 'eg'
  if (tg) {
    selectedTitleGroupId.value = tg.id
    titleGroupStore.id = tg.id
    titleGroupStore.content_type = tg.content_type
    titleGroupStore.name = tg.name
    titleGroupStore.original_release_date = tg.original_release_date
    titleGroupStore.original_release_date_only_year_known = tg.original_release_date_only_year_known
    if ('edition_groups' in tg) {
      titleGroupStore.edition_groups = tg.edition_groups
    } else if (editionRef.value) {
      editionRef.value.action = 'create'
    }
    hydrateTitleGroup(tg.id)
  }
}

function onEditionDataFound(eg: UserCreatedEditionGroup) {
  if (editionRef.value) editionRef.value.updateEditionGroupForm(eg)
}

function onEditionDone(eg: EditionGroupInfoLite) {
  selectedEdition.value = eg
  editionGroupStore.id = eg.id
  editionGroupStore.details = eg.details
  editionGroupStore.source = eg.source
  egLocked.value = true
  catalogAccordion.value = ''
}

function resetCatalogSelection() {
  lookupSeq++
  malImporting.value = false
  resolvedAnimeMeta.value = null
  single.anidb_id = single.anilist_id = single.mal_id = single.tmdb_id = single.tvdb_id = single.imdb_id = ''

  selectedTitleGroupId.value = 0
  hydratedSelectedTg.value = null
  titleGroupStore.$reset()
  editionGroupStore.$reset()
  selectedEdition.value = null
  tgLocked.value = false
  egLocked.value = false
  catalogAccordion.value = ''
}

function onCancel() {
  if (selectedTitleGroupId.value !== 0) {
    router.push(`/title-group/${selectedTitleGroupId.value}`)
  } else {
    router.push('/anime')
  }
}

function pickMatchingEditionId(): number {
  if (editionGroupStore.id !== 0) return editionGroupStore.id
  const editions = hydratedSelectedTg.value?.edition_groups ?? []
  const wantBlu = meta.source.toLowerCase().includes('blu')
  const found = editions.find((eg) => {
    const src = (eg.source ?? '').toLowerCase()
    return wantBlu ? src.includes('blu') : src.includes('web')
  })
  return found?.id ?? 0
}

function submitSingle() {
  if (malImporting.value || !singleFile.value || !fileValidated.value) return
  submitting.value = true
  errorMsg.value = ''
  const form = new FormData()
  form.append('nzb_file', singleFile.value)
  if (singleNfo.value) form.append('nfo_file', singleNfo.value)
  const finalName = single.release_name.trim() || computedReleaseName.value
  form.append('release_name', finalName)
  form.append('category_id', String(single.category_id))

  const tgId = selectedTitleGroupId.value || titleGroupStore.id
  if (tgId !== 0) {
    form.append('title_group_id', String(tgId))
    const egId = pickMatchingEditionId()
    if (egId !== 0) {
      form.append('edition_group_id', String(egId))
    }
  }
  if (single.anidb_id.trim()) form.append('anidb_id', single.anidb_id.trim())
  if (single.mal_id.trim()) form.append('mal_id', single.mal_id.trim())
  if (single.anilist_id.trim()) form.append('anilist_id', single.anilist_id.trim())
  if (single.tmdb_id.trim()) form.append('tmdb_id', single.tmdb_id.trim())
  if (single.tvdb_id.trim()) form.append('tvdb_id', single.tvdb_id.trim())
  if (single.imdb_id.trim()) form.append('imdb_id', single.imdb_id.trim())

  uploadSingleNzb(form)
    .then((created) => {
      const request = route.query.request
      if (typeof request === 'string' && /^[1-9]\d*$/.test(request)) {
        router.push({ path: '/requests/' + request, query: { nzb: created.id } })
      } else if (tgId !== 0) {
        const query = meta.season !== 'PACK' && meta.episode !== 'ALL' ? '?view=episodes' : ''
        router.push(`/title-group/${tgId}${query}`)
      } else {
        router.push(`/nzb/${created.id}`)
      }
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      submitting.value = false
    })
}

function submitBatch() {
  if (batchFiles.value.length === 0) return
  submitting.value = true
  errorMsg.value = ''
  batchResult.value = null
  const form = new FormData()
  for (const f of batchFiles.value) {
    form.append('nzb_files', f)
  }
  form.append('category_id', String(batchCategory.value))
  batchImportNzbs(form)
    .then((res) => {
      batchResult.value = res
    })
    .catch((err) => {
      errorMsg.value = err instanceof Error ? err.message : t('general.error')
    })
    .finally(() => {
      submitting.value = false
    })
}

onMounted(() => {
  const initialStoreTgId = titleGroupStore.id
  if (initialStoreTgId !== 0) {
    selectedTitleGroupId.value = initialStoreTgId
    onTitleGroupDone()
  }

  const malQuery = route.query.mal
  const anidbQuery = route.query.anidb
  const anilistQuery = route.query.anilist
  const resolveQuery = route.query.resolve
  if (typeof anidbQuery === 'string' && anidbQuery.trim()) {
    malQuickInput.value = anidbQuery.trim().startsWith('http') ? anidbQuery.trim() : `anidb:${anidbQuery.trim()}`
    onQuickImportMal()
  } else if (typeof anilistQuery === 'string' && anilistQuery.trim()) {
    malQuickInput.value = anilistQuery.trim().startsWith('http') ? anilistQuery.trim() : `anilist:${anilistQuery.trim()}`
    onQuickImportMal()
  } else if (typeof malQuery === 'string' && malQuery.trim()) {
    malQuickInput.value = malQuery.trim().startsWith('http') ? malQuery.trim() : `mal:${malQuery.trim()}`
    onQuickImportMal()
  } else if (typeof resolveQuery === 'string' && resolveQuery.trim()) {
    malQuickInput.value = resolveQuery.trim()
    onQuickImportMal()
  }

  getUploadInformation()
    .then((info) => {
      uploadInfo.value = info
    })
    .catch(() => {})

  searchTorrents({
    page: 1,
    page_size: 50,
    title_group_include_empty_groups: true,
    order_by_column: TorrentSearchOrderByColumn.TorrentCreatedAt,
    order_by_direction: OrderByDirection.Asc,
  })
    .then((res) => {
      catalogTitles.value = res.results

      if (selectedTitleGroupId.value !== 0) {
        hydrateTitleGroup(selectedTitleGroupId.value)
      }
    })
    .catch(() => {})
})

onUnmounted(() => {
  titleGroupStore.$reset()
  editionGroupStore.$reset()
})
</script>

<style scoped>
.upload-top-banner {
  position: relative;
  width: 100%;
  height: 11.5rem;
  border-radius: 0.9rem;
  overflow: hidden;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  margin-bottom: 1.5rem;
}

.upload-top-banner-img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center 28%;
}

.upload-top-banner-overlay {
  position: relative;
  z-index: 1;
  height: 100%;
  display: flex;
  align-items: center;
  padding: 1.25rem 2.25rem;
  background: linear-gradient(
    90deg,
    color-mix(in srgb, var(--p-surface-950) 80%, transparent) 0%,
    color-mix(in srgb, var(--p-surface-950) 72%, transparent) 45%,
    transparent 100%
  );
}

.banner-serif-title {
  font-size: 2.5rem;
  font-weight: 700;
  font-style: italic;
  color: var(--p-surface-0);
  line-height: 1.05;
}

.banner-tagline {
  margin-top: 0.25rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--p-surface-0);
  opacity: 0.92;
}

.upload-main-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 20.5rem;
  gap: 1.5rem;
  align-items: start;
}

@media (width < 992px) {
  .upload-main-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.upload-form-card,
.upload-preview-card {
  padding: 1.5rem;
  border-radius: 0.95rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.upload-card-head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 1rem;
}

.upload-mint-heading {
  margin: 0;
  color: var(--color-primary);
  font-size: 1.85rem;
  font-weight: 700;
}

.upload-subtitle {
  margin: 0.25rem 0 0;
  color: var(--p-text-muted-color);
  font-size: 0.95rem;
}

.batch-toggle-btn {
  padding: 0.42rem 0.85rem;
  border-radius: 0.5rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  font-size: 0.82rem;
  font-weight: 600;
  cursor: pointer;
}

.batch-toggle-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.upload-divider {
  border: 0;
  border-top: 1px solid var(--color-border);
  margin: 1rem 0 1.5rem;
}

.upload-form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.sr-only-input {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
}

.nzb-dropzone {
  padding: 1.65rem 1.5rem;
  border-radius: 0.8rem;
  border: 1.5px dashed var(--color-border);
  background-color: color-mix(in srgb, var(--color-background-secondary) 65%, transparent);
  text-align: center;
  cursor: pointer;
  transition:
    border-color 0.15s ease,
    background-color 0.15s ease;
}

.nzb-dropzone:hover,
.nzb-dropzone.is-dragging {
  border-color: var(--color-primary);
  background-color: color-mix(in srgb, var(--color-primary) 7%, var(--color-background-secondary));
}

.dropzone-cloud-icon {
  font-size: 2.15rem;
  color: var(--p-text-muted-color);
}

.dropzone-prompt {
  margin-top: 0.5rem;
  font-size: 1.05rem;
  font-weight: 700;
  color: var(--p-text-color);
}

.selected-file-pill {
  max-width: 34rem;
  margin: 1rem auto 0;
  padding: 0.7rem 1rem;
  border-radius: 0.65rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  text-align: left;
}

.file-pill-left {
  display: flex;
  align-items: center;
  gap: 1rem;
  min-width: 0;
}

.file-doc-icon {
  font-size: 1.45rem;
  color: var(--p-text-muted-color);
}

.file-pill-meta {
  min-width: 0;
}

.file-pill-name {
  font-size: 0.95rem;
  font-weight: 700;
  color: var(--p-text-color);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.file-pill-size {
  margin-top: 0.25rem;
  font-size: 0.8rem;
  color: var(--p-text-muted-color);
}

.file-check-circle {
  width: 1.65rem;
  height: 1.65rem;
  border-radius: 50%;
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 0.85rem;
  font-weight: 700;
  flex-shrink: 0;
}

.file-check-circle.is-invalid {
  background-color: var(--color-hover);
  color: var(--p-text-color);
}

.fields-row-anime {
  display: grid;
  grid-template-columns: minmax(0, 2fr) minmax(0, 1fr) minmax(0, 1fr);
  gap: 1rem;
}

.fields-row-three {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 1rem;
}

.fields-row-two {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1rem;
}

@media (width < 768px) {
  .fields-row-anime,
  .fields-row-three,
  .fields-row-two {
    grid-template-columns: minmax(0, 1fr);
  }
}

.field-label {
  display: block;
  margin-bottom: 0.25rem;
  font-size: 0.86rem;
  font-weight: 700;
  color: var(--p-text-color);
}

.form-actions-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  margin-top: 0.5rem;
}

.btn-cancel-outline {
  padding: 0.65rem 1.45rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.95rem;
  font-weight: 700;
  cursor: pointer;
}

.btn-cancel-outline:hover {
  border-color: var(--p-text-muted-color);
}

.btn-publish-mint {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.68rem 1.55rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-primary);
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-size: 0.95rem;
  font-weight: 700;
  cursor: pointer;
}

.btn-publish-mint:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.preview-mint-heading {
  margin: 0 0 1rem;
  color: var(--color-primary);
  font-size: 1.35rem;
  font-weight: 700;
}

.preview-poster-wrap {
  width: 100%;
  border-radius: 0.75rem;
  overflow: hidden;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.preview-poster-img {
  width: 100%;
  aspect-ratio: 2 / 3;
  object-fit: cover;
  display: block;
}

.preview-release-title {
  margin-top: 1rem;
  font-size: 1.15rem;
  font-weight: 800;
  color: var(--p-text-color);
  word-break: break-word;
}

.preview-status-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  margin-top: 0.5rem;
  padding: 0.38rem 0.85rem;
  border-radius: 0.5rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  font-size: 0.85rem;
  font-weight: 600;
}

.preview-status-pill.is-validated {
  border-color: color-mix(in srgb, var(--color-primary) 60%, transparent);
  background-color: color-mix(in srgb, var(--color-primary) 14%, transparent);
  color: var(--color-primary);
}

.mal-import-box {
  padding: 0.85rem 1rem;
  border-radius: 0.75rem;
  border: 1px solid color-mix(in srgb, var(--color-primary) 35%, var(--color-border));
  background-color: color-mix(in srgb, var(--color-primary) 6%, var(--color-background-primary));
}

.mal-import-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.mal-imported-strip {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.mal-imported-badge,
.mal-preview-score {
  padding: 0.16rem 0.55rem;
  border-radius: 0.4rem;
  background-color: color-mix(in srgb, var(--p-amber-400) 18%, transparent);
  border: 1px solid color-mix(in srgb, var(--p-amber-400) 45%, transparent);
  color: var(--p-amber-400);
  font-size: 0.78rem;
  font-weight: 800;
}

.provider-id-chip {
  padding: 0.16rem 0.52rem;
  border-radius: 0.4rem;
  border: 1px solid color-mix(in srgb, var(--color-primary) 42%, var(--color-border));
  background-color: color-mix(in srgb, var(--color-primary) 12%, var(--color-background-secondary));
  color: var(--color-primary);
  font-size: 0.76rem;
  font-weight: 700;
}
</style>
