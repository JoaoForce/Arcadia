<template>
  <div class="auth-view">
    <h1 class="auth-title">{{ siteName }}<span v-if="!siteName.toLowerCase().includes('nzb')"> NZB</span></h1>
    <div class="auth-links">
      <RouterLink to="/apply" v-if="route.path !== '/apply' && route.path !== '/register'">
        {{ t('user.apply') }}
      </RouterLink>
      <RouterLink to="/login" v-if="route.path !== '/login'">{{ t('user.login') }}</RouterLink>
      <a v-if="guestIrcEnabled()" href="#" @click.prevent="openGuestIrcWebchat">{{ t('irc.webchat_help') }}</a>
    </div>
    <LoginForm v-if="route.path.includes('login')" />
    <RegisterForm v-if="route.path.includes('register')" />
    <ApplyForm v-if="route.path.includes('apply')" />
    <ResetPasswordForm v-if="route.path.includes('reset-password')" />
  </div>
</template>
<script lang="ts" setup>
import { config } from '@/config'
import ApplyForm from '@/components/auth/ApplyForm.vue'
import LoginForm from '@/components/auth/LoginForm.vue'
import RegisterForm from '@/components/auth/RegisterForm.vue'
import ResetPasswordForm from '@/components/auth/ResetPasswordForm.vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { useRoute } from 'vue-router'
import { guestIrcEnabled, openGuestIrcWebchat } from '@/services/irc'

const route = useRoute()
const { t } = useI18n()
const siteName = config.site_name
</script>

<style>
.auth-view {
  min-height: 90vh;
  padding: 2rem 0;
  align-items: center;
  display: flex;
  flex-direction: column;
  justify-content: center;
}

.auth-title {
  font-size: 2rem;
  letter-spacing: -0.03em;
  color: var(--p-text-color);
  margin: 0 0 1rem;
}
.auth-title span,
.auth-links a {
  color: var(--color-primary);
}
.auth-view .form {
  border-radius: 1rem;
  border: 1px solid var(--color-border);
  padding: 1.5rem;
  background: var(--color-background-secondary);
  max-width: 100%;
}
.auth-view .form :is(.p-inputtext, .p-password) {
  width: 100%;
  min-width: 0;
}
.form-item {
  margin-top: 0.5rem;
}

.auth-links {
  text-align: center;
  margin-bottom: 1rem;
}

.auth-links a + a {
  margin-left: 1rem;
}
</style>
