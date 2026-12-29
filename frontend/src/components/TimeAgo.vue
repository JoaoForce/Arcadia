<template>
  <time :datetime="date" v-tooltip.top="formatDate(date)">{{ timeAgo(date, locale) }}</time>
</template>

<script setup lang="ts">
import { formatDate, timeAgo } from '@/services/helpers'

import { useI18n } from 'vue-i18n'
const { locale } = useI18n()
defineProps<{
  date: string
}>()
</script>
