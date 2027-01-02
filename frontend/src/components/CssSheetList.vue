<template>
  <div class="actions text-center">
    <RouterLink class="staff-create" to="/css-sheets/new" v-if="showStaffActions">
      <i class="pi pi-plus" aria-hidden="true" /> {{ t('css_sheet.create_sheet') }}
    </RouterLink>
  </div>
  <div class="sheets">
    <div v-for="sheet in cssSheets" :key="sheet.name" class="sheet">
      <img :src="sheet.preview_image_url" width="300" :alt="sheet.name" class="cursor-pointer" @click="emit('sheetClicked', sheet)" />
      <div class="name">
        {{ sheet.name }} <span v-if="defaultSheetName === sheet.name">({{ t('general.default') }})</span>
        <RouterLink :aria-label="t('user_settings.edit_css_sheet')" :to="{ name: 'EditCssSheet', params: { name: sheet.name } }">
          <i v-if="showStaffActions" class="pi pi-pen-to-square ml-1" style="color: var(--p-text-color)" v-tooltip.top="t('user_settings.edit_css_sheet')" />
        </RouterLink>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { getCSSSheets, type CssSheet } from '@/services/api-schema'
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'

defineProps<{
  showStaffActions?: boolean
}>()
const emit = defineEmits<{
  sheetClicked: [CssSheet]
}>()

const { t } = useI18n()

const cssSheets = ref<CssSheet[]>([])
const defaultSheetName = ref<string>('')

onMounted(() => {
  getCSSSheets().then((sheets) => {
    cssSheets.value = sheets.css_sheets
    defaultSheetName.value = sheets.default_sheet_name
  })
})
</script>

<style scoped>
.sheets {
  display: flex;
  flex-wrap: wrap;
  max-width: 100%;
}
.sheet {
  min-width: 0;
  margin: 0.5rem;
  img {
    max-width: 100%;
    height: auto;
    border-radius: 0.5rem;
  }
  .name {
    text-align: center;
    font-weight: bold;
  }
}
</style>
