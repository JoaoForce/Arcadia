<template>
  <div class="not-found-container">
    <div class="not-found-content">
      <div class="error-code">404</div>
      <h1 class="error-title">{{ t('error.page_not_found') }}</h1>
      <p class="error-message">{{ t('error.missing_page') }}</p>
      <router-link to="/" class="home-button">
        <i class="pi pi-home"></i>
        {{ t('error.back_to_home') }}
      </router-link>
      <router-link to="/anime" class="home-button">{{ t('nav.catalog') }}</router-link>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
</script>

<style scoped>
.not-found-container {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 60vh;
  padding: 2rem;
}

.not-found-content {
  text-align: center;
  max-width: 500px;
}

.error-code {
  color: var(--p-primary-color);
  font-size: clamp(4rem, 16vw, 8rem);
  font-weight: bold;
  line-height: 1;
  margin-bottom: 1rem;
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 0.5rem;
}

.error-title {
  font-size: 1.75rem;
  margin-bottom: 0.5rem;
  color: var(--p-text-color);
}

.error-message {
  font-size: 1.1rem;
  color: var(--p-text-muted-color);
  margin-bottom: 1.5rem;
}

.home-button {
  margin: 0.5rem;
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.75rem 1.5rem;
  background-color: var(--p-primary-color);
  color: var(--p-primary-contrast-color);
  border-radius: 0.5rem;
  text-decoration: none;
  font-weight: 500;
  transition: background-color 0.2s;
}

.home-button:hover {
  background-color: var(--p-primary-hover-color);
}
</style>
