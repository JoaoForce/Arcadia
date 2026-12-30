<template>
  <div class="desktop-actions hidden md:flex">
    <RouterLink
      v-if="userStore.permissions.includes('upload_nzb') || userStore.permissions.includes('upload_torrent')"
      to="/nzb/upload"
      class="send-nzb-btn"
      @click="useTitleGroupStore().$reset()"
    >
      <i class="pi pi-plus send-nzb-icon" aria-hidden="true" />
      <span>{{ locale === 'pt-BR' ? 'Enviar NZB' : 'Upload NZB' }}</span>
    </RouterLink>

    <span class="action-divider" aria-hidden="true" />

    <RouterLink to="/notifications" class="bell-link" :aria-label="t('notification.notification', 2)">
      <i class="pi pi-bell" />
      <span v-if="hasUnreadNotifications" class="bell-dot" />
    </RouterLink>

    <div class="profile-trigger-wrap" @mouseenter="show" @mouseleave="onLeaveUserIcon">
      <RouterLink :to="`/user/${user.id}`" class="profile-trigger">
        <img v-if="user.avatar && user.avatar.trim()" :src="user.avatar" :alt="user.username" class="avatar-circle" />
        <span v-else class="avatar-circle avatar-cat" aria-hidden="true">
          <svg viewBox="0 0 36 36" fill="none">
            <circle cx="18" cy="18" r="17" fill="currentColor" opacity="0.22" />
            <path d="M9 14L11 7l5.5 4.2h3L25 7l2 7c1.4 2 2 4.2 2 6.5C29 25.8 24.2 29 18 29S7 25.8 7 20.5c0-2.3.6-4.5 2-6.5Z" fill="currentColor" />
            <ellipse cx="14" cy="19.5" rx="1.7" ry="1.3" class="cat-eye" />
            <ellipse cx="22" cy="19.5" rx="1.7" ry="1.3" class="cat-eye" />
          </svg>
        </span>
        <span class="profile-name">{{ user.username }}</span>
        <i class="pi pi-chevron-down profile-caret" aria-hidden="true" />
      </RouterLink>

      <Popover v-if="Popover" ref="op" :dismissable="false" @mouseleave="onLeavePopover" @mouseenter="isHoveringDropdown = true">
        <div class="popover-menu flex flex-column gap-1">
          <RouterLink v-for="item in extraMenuItems" :key="item.route" :to="item.route" class="menu-row">
            <i :class="item.icon" />
            <small class="font-medium">{{ item.label }}</small>
          </RouterLink>
          <div class="menu-sep" />
          <RouterLink v-for="item in profileNavItems(user.id)" :key="item.route" :to="item.route" class="menu-row">
            <i :class="item.icon" />
            <small class="font-medium">{{ item.label }}</small>
          </RouterLink>
          <div class="menu-sep" />
          <button type="button" class="menu-row menu-btn" @click="toggleTheme">
            <i :class="isDark ? 'pi pi-sun' : 'pi pi-moon'" />
            <small class="font-medium">{{ t('nav.toggle_dark_mode') }}</small>
          </button>
          <button type="button" class="menu-row menu-btn" @click="toggleLocale">
            <i class="pi pi-globe" />
            <small class="font-medium">{{ locale === 'pt-BR' ? 'Idioma: PT-BR → EN' : 'Language: EN → PT-BR' }}</small>
          </button>
          <div class="danger menu-row cursor-pointer" @click="logOut">
            <i class="pi pi-sign-out" />
            <small class="font-medium">{{ t('user.logout') }}</small>
          </div>
        </div>
      </Popover>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, ref, shallowRef } from 'vue'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { useUserStore } from '@/stores/user'
import { useNotificationsStore } from '@/stores/notifications'
import { useTitleGroupStore } from '@/stores/titleGroup'
import { visibleStaffDashboardTabs } from '@/services/staffDashboard'
import { logOut, profileNavItems } from '../navItems'
import type PopoverComponent from 'primevue/popover'

const { t, locale } = useI18n()
const Popover = shallowRef<typeof PopoverComponent | null>(null)
const op = ref<InstanceType<typeof PopoverComponent> | null>(null)
const userStore = useUserStore()
const user = useUserStore()
const notificationsStore = useNotificationsStore()
const isHoveringDropdown = ref(false)
const isDark = ref(document.documentElement.classList.contains('dark-theme'))

let isHoveringUserIcon = false

const hasUnreadNotifications = computed(() => Object.values(notificationsStore.$state).some((v) => typeof v === 'number' && v > 0))

const extraMenuItems = computed(() => {
  const perms = userStore.permissions
  const pt = locale.value === 'pt-BR'
  return [
    { label: pt ? 'Todos os NZBs (Busca Avançada)' : 'All NZBs (Advanced Search)', icon: 'pi pi-cloud', route: '/nzb' },
    { label: t('nav.series'), icon: 'pi pi-th-large', route: '/series' },
    { label: t('nav.collages'), icon: 'pi pi-images', route: '/collages' },
    { label: t('nav.wiki'), icon: 'pi pi-book', route: '/wiki/article/2' },
    { label: t('nav.nzb_integrations'), icon: 'pi pi-link', route: '/nzb/integrations' },
    ...(perms.includes('moderate_nzb') || visibleStaffDashboardTabs(perms).length > 0
      ? [{ label: t('nav.staff_dashboard'), icon: 'pi pi-shield', route: '/staff-dashboard' }]
      : []),
  ]
})

function toggleTheme() {
  isDark.value = !isDark.value
  document.documentElement.classList.toggle('dark-theme', isDark.value)
  localStorage.setItem('arcadia_theme', isDark.value ? 'dark' : 'light')
}

function toggleLocale() {
  const next = locale.value === 'pt-BR' ? 'en' : 'pt-BR'
  locale.value = next
  localStorage.setItem('arcadia_locale', next)
}

const onLeavePopover = () => {
  isHoveringDropdown.value = false
  op.value?.hide()
}

const show = (event: Event) => {
  isHoveringUserIcon = true
  const target = event.currentTarget
  const showPopover = () => {
    if (isHoveringUserIcon || isHoveringDropdown.value) {
      op.value?.show(event, target)
    }
  }
  if (Popover.value) {
    showPopover()
    return
  }
  import('primevue/popover').then(
    (mod) => {
      Popover.value = mod.default ?? mod
      return nextTick().then(showPopover)
    },
    () => {},
  )
}

const onLeaveUserIcon = () => {
  isHoveringUserIcon = false
  setTimeout(() => {
    if (!isHoveringDropdown.value) {
      op.value?.hide()
    }
  }, 120)
}
</script>

<style scoped>
.desktop-actions {
  align-items: center;
  gap: 1rem;
}

.send-nzb-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.45rem 0.95rem;
  border-radius: 0.55rem;
  background-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-size: 0.875rem;
  font-weight: 700;
  text-decoration: none;
  white-space: nowrap;
}

.send-nzb-icon {
  font-size: 0.78rem;
  font-weight: 700;
}

.action-divider {
  width: 1px;
  height: 1.35rem;
  background-color: var(--color-border);
}

.bell-link {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--p-text-muted-color);
  font-size: 1.1rem;
  text-decoration: none;
}

.bell-link:hover {
  color: var(--p-text-color);
}

.bell-dot {
  position: absolute;
  top: -0.15rem;
  right: -0.15rem;
  width: 0.45rem;
  height: 0.45rem;
  border-radius: 50%;
  background-color: var(--color-primary);
}

.profile-trigger {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--p-text-color);
  text-decoration: none;
}

.avatar-circle {
  width: 2rem;
  height: 2rem;
  border-radius: 50%;
  object-fit: cover;
  border: 1px solid var(--color-border);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background-color: var(--color-background-primary);
  color: var(--p-text-color);
}

.avatar-cat {
  background-color: color-mix(in srgb, var(--color-secondary) 38%, var(--p-surface-500));
}

.avatar-cat svg {
  width: 1.85rem;
  height: 1.85rem;
  color: var(--p-surface-950);
}

.cat-eye {
  fill: var(--color-primary);
}

.profile-name {
  font-size: 0.9rem;
  font-weight: 600;
}

.profile-caret {
  font-size: 0.72rem;
  color: var(--p-text-muted-color);
}

.popover-menu {
  min-width: 13.5rem;
}

.menu-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.38rem 0.5rem;
  border-radius: 0.4rem;
  color: var(--p-text-color);
  text-decoration: none;
}

.menu-row:hover {
  background-color: var(--color-hover);
}

.menu-btn {
  width: 100%;
  border: 0;
  background: transparent;
  cursor: pointer;
  text-align: left;
  font-family: inherit;
}

.menu-sep {
  height: 1px;
  margin: 0.25rem 0;
  background-color: var(--color-border);
}
</style>
