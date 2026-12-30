<template>
  <div class="flex flex-wrap gap-1 align-items-center">
    <Tag :severity="severity" :value="t('nzb.' + state)" :title="t('nzb.observation')" />
    <small v-if="release.availability_checked_at">{{ new Date(release.availability_checked_at).toLocaleString(locale) }}</small>
    <Tag v-if="release.segment_count === 1 && release.total_size_bytes > 1000000000" severity="warn" :value="t('nzb.suspicious')" />
    <Tag v-if="!release.title_group_id" severity="secondary" :value="t('nzb.unlinked')" />
    <Tag v-else-if="!release.edition_group_id" severity="secondary" :value="t('nzb.no_edition')" />
  </div>
</template>
<script setup lang="ts">
import { computed } from 'vue'
import { Tag } from 'primevue'
import { useI18n } from 'vue-i18n'
import type { NzbReleaseSummary } from '@/services/api/nzbService'
const { t, locale } = useI18n()
const props = defineProps<{ release: NzbReleaseSummary }>()
const state = computed(() => props.release.availability ?? 'unknown')
const severity = computed(() => (({ available: 'success', partial: 'warn', unavailable: 'danger', unknown: 'secondary' }) as const)[state.value])
</script>
