<template>
  <div class="nzb-title-group-table surface-card border-round">
    <div v-for="group in groupedSections" :key="group.key" class="edition-section">
      <div class="edition-group-header flex align-items-center gap-1">
        <template v-if="group.edition">
          <EditionGroupSlug :editionGroup="group.edition" />
          <i
            v-if="showActionBtns && canEditEdition(group.edition)"
            v-tooltip.top="t('edition_group.edit_edition_group')"
            class="action pi pi-pen-to-square ml-1"
            @click="openEditEdition(group.edition)"
          />
          <i
            v-if="showActionBtns && canDeleteEdition(group.edition)"
            v-tooltip.top="t('edition_group.delete_edition_group')"
            class="action pi pi-trash ml-1"
            @click="openDeleteEdition(group.edition.id)"
          />
        </template>
        <span v-else>{{ t('nzb.title') }}</span>
      </div>

      <div v-if="group.items.length === 0" class="empty-edition-label">
        {{ t('nzb.empty') }}
      </div>

      <div v-for="nzb in group.items" :key="nzb.id" class="nzb-item-block">
        <div class="nzb-row">
          <div class="cell-check">
            <i class="pi pi-verified" :class="nzb.status === 'approved' ? 'status-approved' : 'status-pending'" v-tooltip.top="nzb.status" />
          </div>

          <div class="cell-slug">
            <RouterLink v-if="preview" :to="`/title-group/${title_group.id}?nzbId=${nzb.id}`" class="slug-link">
              <span v-for="(part, idx) in buildSlugParts(nzb)" :key="idx">
                <span v-if="idx > 0" class="slash"> / </span>
                <span :class="{ 'font-bold': part.bold }">{{ part.text }}</span>
              </span>
            </RouterLink>
            <a v-else class="slug-link cursor-pointer" @click="toggleExpand(nzb.id)">
              <span v-for="(part, idx) in buildSlugParts(nzb)" :key="idx">
                <span v-if="idx > 0" class="slash"> / </span>
                <span :class="{ 'font-bold': part.bold }">{{ part.text }}</span>
              </span>
            </a>
          </div>

          <div class="cell-date text-sm">
            <TimeAgo :date="nzb.created_at" />
            {{ ' ' + t('general.by') + ' ' }}
            <RouterLink v-if="!nzb.uploaded_as_anonymous && nzb.uploaded_by_id > 0" :to="`/user/${nzb.uploaded_by_id}`">
              {{ nzb.uploaded_by_username }}
            </RouterLink>
            <span v-else>{{ t('general.anonymous') }}</span>
          </div>

          <div class="cell-actions">
            <i v-if="canDownload" v-tooltip.top="t('nzb.download')" class="action pi pi-download" @click="onDownload(nzb)" />
            <i
              v-if="canDownload && defaultPushTarget"
              v-tooltip.top="`${t('nzb.push')}: ${defaultPushTarget.display_name}`"
              class="action pi pi-send"
              @click="onQuickPush(nzb)"
            />
            <RouterLink v-tooltip.top="t('nzb.details')" :to="`/nzb/${nzb.id}`" class="action pi pi-external-link action-link" />
            <i v-if="showActionBtns && canModerate" v-tooltip.top="t('nzb.delete')" class="action pi pi-trash" @click="onDeleteNzb(nzb)" />
          </div>

          <div class="cell-size text-sm">{{ bytesToReadable(nzb.total_size_bytes) }}</div>

          <div class="cell-stat text-sm">
            <span class="grabs-count" v-tooltip.top="t('nzb.grabs')">{{ formatNumber(nzb.grab_count) }}</span>
          </div>
        </div>

        <div v-if="!preview && expandedIds.has(nzb.id)" class="nzb-expansion">
          <div class="pre-style release-name">{{ nzb.release_name }}</div>
          <div class="flex flex-wrap gap-2 text-xs mb-2 opacity-80">
            <span v-if="nzb.primary_group"
              ><strong>{{ t('nzb.group') }}:</strong> {{ nzb.primary_group }}</span
            >
            <span
              ><strong>{{ t('nzb.files') }}:</strong> {{ nzb.file_count }}</span
            >
            <span
              ><strong>{{ t('nzb.segments') }}:</strong> {{ nzb.segment_count }}</span
            >
            <span
              ><strong>SHA-256:</strong> <code>{{ nzb.binary_sha256_hex.slice(0, 16) }}…</code></span
            >
          </div>
          <Skeleton v-if="loadingDetailIds.has(nzb.id)" height="6rem" />
          <Accordion v-else-if="detailsById[nzb.id]" :value="['nfo', 'files']" multiple class="dense-accordion">
            <AccordionPanel v-if="detailsById[nzb.id]?.nfo_content" value="nfo">
              <AccordionHeader>{{ t('nzb.nfo') }}</AccordionHeader>
              <AccordionContent>
                <pre class="nfo-pre m-0 p-2 border-round overflow-auto text-xs">{{ detailsById[nzb.id]?.nfo_content }}</pre>
              </AccordionContent>
            </AccordionPanel>
            <AccordionPanel value="files">
              <AccordionHeader>{{ t('nzb.file_list') }} ({{ detailsById[nzb.id]?.files.length ?? 0 }})</AccordionHeader>
              <AccordionContent>
                <DataTable :value="detailsById[nzb.id]?.files ?? []" size="small" paginator :rows="25" striped-rows tableStyle="table-layout: fixed">
                  <Column field="position" header="#" style="width: 3.5rem" />
                  <Column :header="t('nzb.release_name')">
                    <template #body="{ data }">{{ data.filename ?? data.subject }}</template>
                  </Column>
                  <Column field="segment_count" :header="t('nzb.segments')" style="width: 6rem" />
                  <Column :header="t('nzb.size')" style="width: 7rem">
                    <template #body="{ data }">{{ bytesToReadable(data.total_size_bytes) }}</template>
                  </Column>
                </DataTable>
              </AccordionContent>
            </AccordionPanel>
          </Accordion>
        </div>
      </div>
    </div>

    <Dialog closeOnEscape modal :header="t('edition_group.edit_edition_group')" v-model:visible="editEditionVisible">
      <CreateOrEditEditionGroup
        v-if="editionFormBeingEdited !== null"
        :titleGroup="title_group"
        :initialEditionGroupForm="editionFormBeingEdited"
        :sendingEditionGroup="savingEdition"
        @validated="onEditionSaved"
      />
    </Dialog>
    <Dialog closeOnEscape modal :header="t('edition_group.delete_edition_group')" v-model:visible="deleteEditionVisible">
      <DeleteDialog
        :message="t('edition_group.confirm_delete_edition_group')"
        :action="() => deleteEditionGroup(editionIdBeingDeleted)"
        :successMessage="t('edition_group.edition_group_deleted_success')"
        @deleted="onEditionDeleted"
      />
    </Dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Accordion, AccordionContent, AccordionHeader, AccordionPanel, Column, DataTable, Dialog, Skeleton } from 'primevue'
import TimeAgo from '@/components/TimeAgo.vue'
import EditionGroupSlug from '@/components/edition_group/EditionGroupSlug.vue'
import CreateOrEditEditionGroup from '@/components/edition_group/CreateOrEditEditionGroup.vue'
import DeleteDialog from '@/components/DeleteDialog.vue'
import { bytesToReadable, formatNumber, getEditionGroupForm } from '@/services/helpers'
import { useUserStore } from '@/stores/user'
import { useConfirmAction } from '@/composables/useConfirmAction'
import { showToast } from '@/main'
import {
  deleteEditionGroup,
  editEditionGroup as editEditionGroupApi,
  type EditionGroupHierarchy,
  type EditionGroupHierarchyLite,
  type TitleGroup,
  type TitleGroupHierarchyLite,
  type UserCreatedEditionGroup,
} from '@/services/api-schema'
import {
  categoryLabel,
  deleteNzbRelease,
  downloadNzbFile,
  getNzbDetail,
  listNzbPushTargets,
  pushNzbToIntegration,
  type NzbPushTargetRow,
  type NzbReleaseDetail,
  type NzbReleaseSummary,
} from '@/services/api/nzbService'

const props = withDefaults(
  defineProps<{
    title_group: TitleGroup | TitleGroupHierarchyLite
    editionGroups: Array<EditionGroupHierarchyLite | EditionGroupHierarchy>
    nzbReleases: NzbReleaseSummary[]
    preview?: boolean
    sortBy?: string
    showActionBtns?: boolean
  }>(),
  {
    preview: false,
    sortBy: 'edition',
    showActionBtns: false,
  },
)

const emit = defineEmits<{
  editionGroupDeleted: [editionGroupId: number]
  mediaAttributesChanged: []
  nzbDeleted: [nzbId: number]
}>()

const { t } = useI18n()
const route = useRoute()
const userStore = useUserStore()
const confirmAction = useConfirmAction()

const expandedIds = ref<Set<number>>(new Set())
const loadingDetailIds = ref<Set<number>>(new Set())
const detailsById = reactive<Record<number, NzbReleaseDetail | undefined>>({})
const pushTargets = ref<NzbPushTargetRow[]>([])

const editEditionVisible = ref(false)
const deleteEditionVisible = ref(false)
const savingEdition = ref(false)
const editionIdBeingEdited = ref<number | null>(null)
const editionIdBeingDeleted = ref(0)
const editionFormBeingEdited = ref<UserCreatedEditionGroup | null>(null)

const canDownload = computed(() => userStore.permissions.includes('download_nzb'))
const canModerate = computed(() => userStore.permissions.includes('moderate_nzb'))
const defaultPushTarget = computed(() => (pushTargets.value.length > 0 ? pushTargets.value[0] : null))

const isFullEdition = (eg: EditionGroupHierarchyLite | EditionGroupHierarchy): eg is EditionGroupHierarchy => 'created_by_id' in eg

function canEditEdition(eg: EditionGroupHierarchyLite | EditionGroupHierarchy): boolean {
  return userStore.permissions.includes('edit_edition_group') || (isFullEdition(eg) && eg.created_by_id === userStore.id)
}

function canDeleteEdition(eg: EditionGroupHierarchyLite | EditionGroupHierarchy): boolean {
  return userStore.permissions.includes('delete_edition_group') || (isFullEdition(eg) && eg.created_by_id === userStore.id)
}

function sortItems(list: NzbReleaseSummary[]): NzbReleaseSummary[] {
  const copy = [...list]
  if (props.sortBy === 'size') {
    return copy.sort((a, b) => b.total_size_bytes - a.total_size_bytes)
  }
  if (props.sortBy === 'seeders' || props.sortBy === 'times_completed') {
    return copy.sort((a, b) => b.grab_count - a.grab_count)
  }
  if (props.sortBy === 'created_at') {
    return copy.sort((a, b) => b.created_at.localeCompare(a.created_at))
  }
  const resRank = (r: string | null) => ['480p', '720p', '1080p', '2160p'].indexOf(r ?? '')
  return copy.sort((a, b) => resRank(a.resolution) - resRank(b.resolution) || a.total_size_bytes - b.total_size_bytes)
}

const groupedSections = computed(() => {
  const knownEditionIds = new Set(props.editionGroups.map((eg) => eg.id))
  const sections: Array<{
    key: string
    edition: EditionGroupHierarchyLite | EditionGroupHierarchy | null
    items: NzbReleaseSummary[]
  }> = []

  for (const eg of props.editionGroups) {
    const matching = props.nzbReleases.filter((r) => r.edition_group_id === eg.id)
    if (matching.length > 0 || !props.preview) {
      sections.push({
        key: `eg-${eg.id}`,
        edition: eg,
        items: sortItems(matching),
      })
    }
  }

  const unassigned = props.nzbReleases.filter((r) => r.edition_group_id === null || !knownEditionIds.has(r.edition_group_id))
  if (unassigned.length > 0) {
    sections.push({
      key: 'eg-unassigned',
      edition: null,
      items: sortItems(unassigned),
    })
  }

  return sections
})

function buildSlugParts(nzb: NzbReleaseSummary): Array<{ text: string; bold?: boolean }> {
  const parts: Array<{ text: string; bold?: boolean }> = []

  if (nzb.is_batch && nzb.season !== null) {
    parts.push({ text: `S${String(nzb.season).padStart(2, '0')} Batch`, bold: true })
  } else if (nzb.season !== null && nzb.episode !== null) {
    const epEnd = nzb.episode_end !== null ? `-E${String(nzb.episode_end).padStart(2, '0')}` : ''
    parts.push({ text: `S${String(nzb.season).padStart(2, '0')}E${String(nzb.episode).padStart(2, '0')}${epEnd}`, bold: true })
  } else if (nzb.absolute_episode !== null) {
    const rev = nzb.revision !== null ? `v${nzb.revision}` : ''
    parts.push({ text: `Ep ${nzb.absolute_episode}${rev}`, bold: true })
  } else if (nzb.is_batch) {
    parts.push({ text: 'Batch', bold: true })
  }

  if (nzb.special_kind) parts.push({ text: nzb.special_kind.toUpperCase(), bold: true })
  if (nzb.resolution) parts.push({ text: nzb.resolution })
  if (nzb.video_codec) parts.push({ text: nzb.video_codec })
  if (nzb.bit_depth) parts.push({ text: nzb.bit_depth })
  if (nzb.source) parts.push({ text: nzb.source })
  for (const hdr of nzb.dynamic_range) {
    parts.push({ text: hdr, bold: true })
  }
  for (const ac of nzb.audio_codecs) {
    parts.push({ text: ac })
  }
  if (nzb.dual_audio) parts.push({ text: t('nzb.dual_audio'), bold: true })
  else if (nzb.multi_audio) parts.push({ text: 'Multi-Audio', bold: true })

  if (nzb.languages.some((l) => l.toLowerCase() === 'pt-br')) {
    parts.push({ text: 'PT-BR', bold: true })
  }

  if (nzb.proper_or_repack) parts.push({ text: 'REPACK', bold: true })

  if (parts.length === 0) {
    const upper = nzb.release_name.toUpperCase()
    for (const fmt of ['FLAC', 'MP3', 'EPUB', 'PDF', 'CBZ', 'CBR']) {
      if (upper.includes(fmt)) parts.push({ text: fmt })
    }
    if (parts.length === 0) parts.push({ text: categoryLabel(nzb.newznab_category_id) })
  }

  if (nzb.release_group) {
    parts.push({ text: nzb.release_group })
  }

  return parts
}

function toggleExpand(nzbId: number) {
  const next = new Set(expandedIds.value)
  if (next.has(nzbId)) {
    next.delete(nzbId)
    expandedIds.value = next
    return
  }
  next.add(nzbId)
  expandedIds.value = next
  if (!detailsById[nzbId] && !loadingDetailIds.value.has(nzbId)) {
    const loading = new Set(loadingDetailIds.value)
    loading.add(nzbId)
    loadingDetailIds.value = loading
    getNzbDetail(nzbId)
      .then((res) => {
        detailsById[nzbId] = res
      })
      .catch(() => {})
      .finally(() => {
        const done = new Set(loadingDetailIds.value)
        done.delete(nzbId)
        loadingDetailIds.value = done
      })
  }
}

function onDownload(nzb: NzbReleaseSummary) {
  downloadNzbFile(nzb.id, nzb.release_name).catch((err) => {
    showToast('', err instanceof Error ? err.message : t('general.error'), 'error', 3000)
  })
}

function onQuickPush(nzb: NzbReleaseSummary) {
  if (!defaultPushTarget.value) return
  pushNzbToIntegration(nzb.id, defaultPushTarget.value.id)
    .then(() => {
      showToast('', t('nzb.push_success'), 'success', 3000)
    })
    .catch((err) => {
      showToast('', err instanceof Error ? err.message : t('general.error'), 'error', 3000)
    })
}

function onDeleteNzb(nzb: NzbReleaseSummary) {
  confirmAction(t('nzb.delete'), () =>
    deleteNzbRelease(nzb.id).then(() => {
      emit('nzbDeleted', nzb.id)
    }),
  )
}

function openEditEdition(eg: EditionGroupHierarchyLite | EditionGroupHierarchy) {
  if (!isFullEdition(eg)) return
  editionIdBeingEdited.value = eg.id
  editionFormBeingEdited.value = getEditionGroupForm(eg)
  editEditionVisible.value = true
}

function onEditionSaved(updated: UserCreatedEditionGroup) {
  if (editionIdBeingEdited.value === null) return
  const eg = props.editionGroups.find((g) => g.id === editionIdBeingEdited.value)
  if (!eg) return
  savingEdition.value = true
  editEditionGroupApi({ ...updated, id: editionIdBeingEdited.value })
    .then((res) => {
      Object.assign(eg, res)
      editEditionVisible.value = false
      emit('mediaAttributesChanged')
    })
    .finally(() => {
      savingEdition.value = false
    })
}

function openDeleteEdition(editionId: number) {
  editionIdBeingDeleted.value = editionId
  deleteEditionVisible.value = true
}

function onEditionDeleted() {
  deleteEditionVisible.value = false
  emit('editionGroupDeleted', editionIdBeingDeleted.value)
}

function checkQueryNzbId() {
  if (props.preview) return
  const raw = route.query.nzbId?.toString()
  if (!raw) return
  const id = Number.parseInt(raw, 10)
  if (Number.isFinite(id) && props.nzbReleases.some((r) => r.id === id) && !expandedIds.value.has(id)) {
    toggleExpand(id)
  }
}

watch(() => props.nzbReleases, checkQueryNzbId)

onMounted(() => {
  checkQueryNzbId()
  if (!props.preview && canDownload.value) {
    listNzbPushTargets()
      .then((targets) => {
        pushTargets.value = targets
      })
      .catch(() => {
        pushTargets.value = []
      })
  }
})
</script>

<style scoped>
.nzb-title-group-table {
  border: 1px solid var(--color-border);
  overflow: hidden;
}

.edition-section + .edition-section {
  border-top: 1px solid var(--color-border);
}

.edition-group-header {
  padding: 0.4rem 0.65rem;
  color: var(--color-primary);
  background-color: var(--color-background-secondary);
  font-size: 0.95rem;
}

.empty-edition-label {
  padding: 0.45rem 0.75rem;
  color: var(--p-text-muted-color);
  font-style: italic;
  font-size: 0.9rem;
}

.nzb-item-block {
  border-top: 1px solid var(--color-border);
}

.nzb-row {
  display: grid;
  grid-template-columns: 1.5em 1fr 13em 7.5em 6em 3em;
  align-items: center;
  gap: 0.5rem;
  padding: 0.4rem 0.65rem;
}

.status-approved {
  color: var(--color-success);
}

.status-pending {
  color: var(--color-warning);
}

.slug-link {
  text-decoration: none;
}

.slash {
  color: var(--p-text-muted-color);
}

.cell-actions {
  display: flex;
  justify-content: center;
  gap: 0.5rem;
}

.action {
  cursor: pointer;
  color: var(--p-text-color);
}

.action-link {
  background-color: transparent;
}

.cell-size {
  text-align: right;
}

.cell-stat {
  text-align: center;
}

.grabs-count {
  color: var(--color-success);
}

.nzb-expansion {
  padding: 0.5rem 0.75rem 0.75rem;
  border-top: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.release-name {
  margin-bottom: 0.5rem;
}

.nfo-pre {
  max-height: 22rem;
  background-color: var(--color-background-inset);
}

@media (width < 768px) {
  .nzb-row {
    grid-template-columns: 1.5em 1fr auto;
  }

  .cell-date {
    grid-column: 2 / -1;
  }
}
</style>
