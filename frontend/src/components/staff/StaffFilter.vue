<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const query = defineModel<string>({ required: true })
defineProps<{ count: number }>()
const { locale } = useI18n()
</script>
<template>
  <label class="staff-filter">
    <i class="pi pi-search" aria-hidden="true"></i>
    <input
      type="search"
      maxlength="128"
      v-model="query"
      :placeholder="locale === 'pt-BR' ? 'Filtrar registros…' : 'Filter records…'"
      :aria-label="locale === 'pt-BR' ? 'Filtrar registros' : 'Filter records'"
    />
    <output>{{ count }}</output>
  </label>
</template>
<style scoped>
.staff-filter {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  border: 1px solid var(--p-surface-600);
  background: var(--p-surface-900);
  padding: 0.75rem 1rem;
  margin: 1rem 0;
  border-radius: 0.6rem;
}
input {
  flex: 1;
  min-width: 0;
  color: inherit;
  font: inherit;
  background: transparent;
  border: none;
}
output {
  color: var(--color-primary);
  font-weight: 700;
}
</style>
