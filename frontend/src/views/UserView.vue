<template>
  <div v-if="user" id="user-view" class="with-sidebar">
    <div class="main flex flex-column gap-3">
      <!-- PROFILE HERO HEADER -->
      <section class="profile-hero-card">
        <div class="profile-hero-top">
          <div>
            <span class="profile-eyebrow">{{ pt ? 'PERFIL DO MEMBRO' : 'MEMBER PROFILE' }}</span>
            <div class="profile-name-row">
              <UsernameEnriched :user="{ ...user, custom_title: null }" displayAllInfo noLink />
            </div>
            <p v-if="user.custom_title" class="profile-custom-title">{{ user.custom_title }}</p>
          </div>

          <div class="profile-actions-wrap">
            <template v-if="isOwnProfile">
              <button type="button" class="nzb-pill-btn is-mint" @click="apiKeysDialogVisible = true">
                <i class="pi pi-key" aria-hidden="true" />
                <span>{{ pt ? 'Chaves de API' : 'API Keys' }}</span>
              </button>
              <RouterLink to="/nzb/history" class="nzb-pill-btn">
                <i class="pi pi-history" aria-hidden="true" />
                <span>{{ pt ? 'Histórico NZB' : 'NZB History' }}</span>
              </RouterLink>
              <RouterLink to="/user-settings" class="nzb-pill-btn">
                <i class="pi pi-cog" aria-hidden="true" />
                <span>{{ pt ? 'Configurações' : 'Settings' }}</span>
              </RouterLink>
            </template>

            <div class="staff-icon-bar">
              <RouterLink v-if="userStore.id !== user.id" :to="`/conversation/new?receiverId=${user.id}&username=${user.username}`" class="icon-chip">
                <i v-tooltip.top="t('user.message_user', [user.username])" class="pi pi-envelope" />
              </RouterLink>
              <button
                v-if="userStore.id !== user.id"
                type="button"
                class="icon-chip"
                :aria-label="t('user.gift.send_gift', [user.username])"
                @click="sendGiftDialogVisible = true"
              >
                <i v-tooltip.top="t('user.gift.send_gift', [user.username])" class="pi pi-gift" />
              </button>
              <button
                v-if="userStore.permissions.includes('set_and_view_user_permissions')"
                type="button"
                class="icon-chip"
                @click="editPermissionsDialogVisible = true"
              >
                <i v-tooltip.top="t('user.manage_permissions')" class="pi pi-key" />
              </button>
              <button v-if="userStore.permissions.includes('change_user_class')" type="button" class="icon-chip" @click="changeUserClassDialogVisible = true">
                <i v-tooltip.top="t('user.change_user_class')" class="pi pi-crown" />
              </button>
              <button v-if="userStore.permissions.includes('lock_user_class')" type="button" class="icon-chip" @click="lockUnlockClassDialogVisible = true">
                <i
                  v-tooltip.top="user.class_locked ? t('user.unlock_user_class') : t('user.lock_user_class')"
                  :class="user.class_locked ? 'pi pi-unlock' : 'pi pi-lock'"
                />
              </button>
              <button
                v-if="userStore.permissions.includes('warn_user') && userStore.id !== user.id"
                type="button"
                class="icon-chip"
                @click="warnUserDialogVisible = true"
              >
                <i v-tooltip.top="t('user.warn')" class="pi pi-exclamation-triangle" />
              </button>
              <button
                v-if="userStore.permissions.includes('remove_user_warning') && userStore.id !== user.id && (user.warned || user.banned)"
                type="button"
                class="icon-chip"
                @click="removeWarningDialogVisible = true"
              >
                <i v-tooltip.top="user.banned ? t('user.remove_ban') : t('user.remove_warning')" class="pi pi-eraser" />
              </button>
              <button
                v-if="userStore.permissions.includes('set_user_custom_title')"
                type="button"
                class="icon-chip"
                @click="setCustomTitleDialogVisible = true"
              >
                <i v-tooltip.top="t('user.set_custom_title')" class="pi pi-id-card" />
              </button>
              <button
                v-if="userStore.id === user.id || userStore.permissions.includes('edit_user')"
                type="button"
                class="icon-chip"
                @click="editUserDialogVisible = true"
              >
                <i v-tooltip.top="t('general.edit')" class="pi pi-pen-to-square" />
              </button>
              <button
                v-if="userStore.id !== user.id && userStore.permissions.includes('generate_reset_password_token')"
                type="button"
                class="icon-chip"
                @click="passwordResetLinkDialogVisible = true"
              >
                <i v-tooltip.top="t('user.generate_password_reset_link')" class="pi pi-lock" />
              </button>
              <button
                v-if="userStore.id !== user.id && userStore.permissions.includes('disable_user_two_factor_authentication')"
                type="button"
                class="icon-chip"
                @click="disableTwoFactorAuthenticationDialogVisible = true"
              >
                <i v-tooltip.top="t('user.disable_two_factor_authentication')" class="pi pi-shield" />
              </button>
            </div>
          </div>
        </div>

        <div class="profile-kpi-strip">
          <div class="kpi-box">
            <span class="kpi-label">{{ pt ? 'Releases NZB enviados' : 'Uploaded NZBs' }}</span>
            <strong class="kpi-val">{{ formatNumber(userNzbUploads.length) }}</strong>
          </div>
          <div v-if="isOwnProfile" class="kpi-box">
            <span class="kpi-label">{{ pt ? 'Downloads NZB' : 'NZB Downloads' }}</span>
            <strong class="kpi-val">{{ formatNumber(ownNzbDownloads.length) }}</strong>
          </div>
          <div class="kpi-box">
            <span class="kpi-label">{{ pt ? 'Títulos catalogados' : 'Cataloged titles' }}</span>
            <strong class="kpi-val">{{ formatNumber(user.title_groups ?? 0) }}</strong>
          </div>
          <div class="kpi-box">
            <span class="kpi-label">{{ pt ? 'Posts no fórum' : 'Forum posts' }}</span>
            <strong class="kpi-val">{{ formatNumber(user.forum_posts ?? 0) }}</strong>
          </div>
        </div>
      </section>

      <!-- BIO / DESCRIPTION -->
      <section class="profile-panel-card">
        <h2 class="panel-mint-title">{{ t('general.description') }}</h2>
        <div v-if="user.description && user.description.trim()" class="bio-body">
          <BBCodeRenderer :content="user.description" />
        </div>
        <p v-else class="empty-note m-0">
          {{ pt ? 'Membro ativo da comunidade privada Arcadia NZB.' : 'Active member of the Arcadia NZB private community.' }}
        </p>
      </section>

      <!-- EXTERNAL ACCESS / NEWZNAB API KEY CARD (OWN PROFILE) -->
      <section v-if="isOwnProfile" class="profile-panel-card">
        <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
          <div>
            <h2 class="panel-mint-title m-0">{{ pt ? 'Acesso Externo & API Newznab' : 'External Access & Newznab API' }}</h2>
            <p class="panel-sub m-0">
              {{
                pt
                  ? 'Use sua chave de API para integrar Prowlarr, Sonarr, Radarr, SABnzbd e NZBGet.'
                  : 'Use your API key to connect Prowlarr, Sonarr, Radarr, SABnzbd, and NZBGet.'
              }}
            </p>
          </div>
          <div class="flex flex-wrap gap-2">
            <RouterLink to="/nzb/integrations" class="nzb-pill-btn">
              <i class="pi pi-link" aria-hidden="true" />
              <span>{{ pt ? 'Guia Newznab' : 'Newznab Guide' }}</span>
            </RouterLink>
            <button type="button" class="nzb-pill-btn is-mint" @click="apiKeysDialogVisible = true">
              <i class="pi pi-plus" aria-hidden="true" />
              <span>{{ pt ? 'Gerenciar Chaves' : 'Manage Keys' }}</span>
            </button>
          </div>
        </div>

        <div class="api-endpoint-box">
          <div>
            <span class="endpoint-label">Endpoint Newznab:</span>
            <code class="endpoint-code">{{ newznabBaseUrl }}</code>
          </div>
          <div>
            <span class="endpoint-label">{{ pt ? 'Chaves ativas:' : 'Active keys:' }}</span>
            <strong class="ml-1">{{ ownApiKeys.length }}</strong>
            <span v-if="ownApiKeys[0]" class="ml-2 text-xs opacity-70">(••••{{ ownApiKeys[0].last_four }})</span>
          </div>
        </div>
      </section>

      <!-- RECENT NZB UPLOADS -->
      <section class="profile-panel-card">
        <div class="flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
          <h2 class="panel-mint-title m-0">{{ pt ? 'Últimos NZBs enviados' : 'Recent NZB Uploads' }}</h2>
          <div class="flex gap-2">
            <RouterLink v-if="isOwnProfile" to="/nzb/upload" class="nzb-pill-btn is-mint">
              <i class="pi pi-plus" aria-hidden="true" />
              <span>{{ pt ? 'Enviar NZB' : 'Upload NZB' }}</span>
            </RouterLink>
            <RouterLink :to="isOwnProfile ? '/nzb/history' : '/nzb'" class="nzb-pill-btn">
              <span>{{ pt ? 'Ver todos →' : 'View all →' }}</span>
            </RouterLink>
          </div>
        </div>

        <div v-if="userNzbUploads.length === 0" class="empty-dashed-box">
          {{ pt ? 'Nenhum arquivo NZB público registrado para este usuário ainda.' : 'No public NZB uploads recorded for this user yet.' }}
        </div>
        <div v-else class="nzb-rows-stack">
          <div v-for="rel in userNzbUploads.slice(0, 8)" :key="rel.id" class="nzb-profile-row">
            <div class="nzb-row-main">
              <RouterLink :to="`/nzb/${rel.id}`" class="nzb-row-link">{{ rel.release_name }}</RouterLink>
              <div class="nzb-row-tags">
                <span class="mini-tag">{{ categoryLabel(rel.newznab_category_id) }}</span>
                <span v-if="rel.resolution" class="mini-tag">{{ rel.resolution }}</span>
                <span v-if="rel.video_codec" class="mini-tag">{{ rel.video_codec }}</span>
                <span class="mini-muted">{{ bytesToReadable(rel.total_size_bytes) }}</span>
              </div>
            </div>
            <div class="nzb-row-date">
              <TimeAgo :date="rel.created_at" />
            </div>
          </div>
        </div>
      </section>

      <!-- EARNED BADGES -->
      <EarnedBadges
        :badges="earnedBadges"
        :userId="user.id"
        :username="user.username"
        @awarded="fetchUser"
        @revoked="(id) => (earnedBadges = earnedBadges.filter((b) => b.id !== id))"
      />

      <!-- LEGACY FALLBACKS ONLY IF LEGACY DATA ACTUALLY EXISTS -->
      <ContentContainer v-if="legacyTracker && showTorrentClients && torrentClients.length > 0" :containerTitle="t('torrent.clients_and_ips')">
        <TorrentClientTable :clients="torrentClients" />
      </ContentContainer>
      <LatestTorrents
        v-if="legacyTracker && uploadedTorrents.length > 0"
        :titleGroups="uploadedTorrents"
        :containerTitle="t('user.uploads')"
        :containerTitleLink="`/catalog?torrent_created_by_username=${encodeURIComponent(user.username)}`"
        type="uploads"
      />
      <LatestTorrents
        v-if="legacyTracker && snatchedTorrents.length > 0"
        :titleGroups="snatchedTorrents"
        :containerTitle="t('user.snatches')"
        :containerTitleLink="`/catalog?torrent_snatched_by_username=${encodeURIComponent(user.username)}&order_by_column=torrent_snatched_at`"
        type="snatches"
      />

      <UserRegistrationIp v-if="userStore.permissions.includes('view_registration_ips')" :key="`registration-ip-${user.id}`" :userId="user.id" />

      <ContentContainer v-if="inviteInfo" :containerTitle="t('invitation.invitation', 1)">
        <div class="invite-info">
          <div>
            <span class="label">{{ t('invitation.invited_by') }}:</span> <UsernameEnriched :user="inviteInfo.sender" />
          </div>
          <div>
            <span class="label">{{ t('invitation.sent_at') }}:</span> <TimeAgo :date="inviteInfo.created_at" />
          </div>
          <div>
            <span class="label">{{ t('user.email') }}:</span> {{ inviteInfo.receiver_email }}
          </div>
          <div>
            <span class="label">{{ t('invitation.message') }}:</span> {{ inviteInfo.message }}
          </div>
        </div>
      </ContentContainer>

      <UserStaffNotes v-if="userStore.permissions.includes('write_user_staff_note')" :key="user.id" :userId="user.id" />
    </div>

    <UserSidebar :user :nzbUploadCount="userNzbUploads.length" :nzbGrabCount="ownNzbDownloads.length" class="sidebar" />
  </div>
  <SidebarPageSkeleton v-else>
    <SkeletonList :count="3" height="15rem" class="gap-3" />
  </SidebarPageSkeleton>

  <Dialog
    v-model:visible="apiKeysDialogVisible"
    closeOnEscape
    modal
    :header="t('user_settings.api_keys')"
    :style="{ width: '64vw' }"
    :breakpoints="{ '767px': '100vw' }"
  >
    <ApiKeysDialog v-if="apiKeysDialogVisible" />
  </Dialog>
  <Dialog v-model:visible="warnUserDialogVisible" closeOnEscape modal :header="t('user.warn_user')">
    <WarnUserDialog @warned="warningCreated" />
  </Dialog>
  <Dialog v-model:visible="removeWarningDialogVisible" closeOnEscape modal :header="user?.banned ? t('user.remove_ban') : t('user.remove_warning')">
    <DeleteDialog
      v-if="removeWarningDialogVisible && user"
      :message="user.banned ? t('user.confirm_remove_ban') : t('user.confirm_remove_warning')"
      :action="() => removeUserWarnings(user!.id)"
      :successMessage="user.banned ? t('user.ban_removed_success') : t('user.warning_removed_success')"
      :label="user.banned ? t('user.remove_ban') : t('user.remove_warning')"
      @deleted="warningRemoved"
    />
  </Dialog>
  <Dialog v-model:visible="editUserDialogVisible" closeOnEscape modal :header="t('user.edit_profile')">
    <EditUserDialog v-if="user" :initialUser="editableUser" :userId="userStore.id === user.id ? undefined : user.id" @done="userEdited" />
  </Dialog>
  <Dialog v-model:visible="editPermissionsDialogVisible" closeOnEscape modal :header="t('user.manage_permissions')">
    <EditPermissionsDialog v-if="editPermissionsDialogVisible && user" :userId="user!.id" @saved="permissionsSaved" />
  </Dialog>
  <Dialog v-model:visible="changeUserClassDialogVisible" closeOnEscape modal :header="t('user.change_user_class')">
    <ChangeUserClassDialog v-if="changeUserClassDialogVisible && user" :userId="user!.id" :currentClassName="user!.class_name" @saved="userClassChanged" />
  </Dialog>
  <Dialog
    v-model:visible="lockUnlockClassDialogVisible"
    closeOnEscape
    modal
    :header="user?.class_locked ? t('user.unlock_user_class') : t('user.lock_user_class')"
  >
    <LockUnlockUserClassDialog v-if="lockUnlockClassDialogVisible && user" :userId="user!.id" :classLocked="user!.class_locked" @saved="classLockChanged" />
  </Dialog>
  <Dialog v-model:visible="setCustomTitleDialogVisible" closeOnEscape modal :header="t('user.set_custom_title')">
    <SetCustomTitleDialog v-if="setCustomTitleDialogVisible && user" :userId="user!.id" :currentCustomTitle="user!.custom_title" @saved="customTitleChanged" />
  </Dialog>
  <Dialog v-model:visible="sendGiftDialogVisible" closeOnEscape modal :header="t('user.gift.send_gift', [user?.username])">
    <SendGiftDialog v-if="sendGiftDialogVisible && user" :receiver="user!.id" @sent="sendGiftDialogVisible = false" />
  </Dialog>
  <Dialog v-model:visible="disableTwoFactorAuthenticationDialogVisible" closeOnEscape modal :header="t('user.disable_two_factor_authentication')">
    <DeleteDialog
      v-if="disableTwoFactorAuthenticationDialogVisible && user"
      :message="t('user.confirm_disable_two_factor_authentication')"
      :action="() => disableUserTwoFactorAuthentication(user!.id)"
      :successMessage="t('user.two_factor_authentication_disabled')"
      :label="t('user.disable_two_factor_authentication')"
      @deleted="disableTwoFactorAuthenticationDialogVisible = false"
    />
  </Dialog>
  <Dialog v-model:visible="passwordResetLinkDialogVisible" closeOnEscape modal :header="t('user.generate_password_reset_link')">
    <PasswordResetLinkDialog v-if="passwordResetLinkDialogVisible && user" :userId="user!.id" />
  </Dialog>
</template>

<script setup lang="ts">
import { legacyTracker } from '@/services/legacy'

import { config } from '@/config'
import { computed, onMounted, ref, watch } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { useUserStore } from '@/stores/user'
import UserSidebar from '@/components/user/UserSidebar.vue'
import ApiKeysDialog from '@/components/user/ApiKeysDialog.vue'
import BBCodeRenderer from '@/components/community/BBCodeRenderer.vue'
import ContentContainer from '@/components/ContentContainer.vue'
import TimeAgo from '@/components/TimeAgo.vue'
import SkeletonList from '@/components/SkeletonList.vue'
import SidebarPageSkeleton from '@/components/SidebarPageSkeleton.vue'
import { useI18n } from 'vue-i18n'
import WarnUserDialog from '@/components/user/WarnUserDialog.vue'
import DeleteDialog from '@/components/DeleteDialog.vue'
import TorrentClientTable from '@/components/user/TorrentClientTable.vue'
import { Dialog } from 'primevue'
import LatestTorrents from '@/components/torrent/LatestTorrents.vue'
import EarnedBadges from '@/components/user/EarnedBadges.vue'
import EditUserDialog from '@/components/user/EditUserDialog.vue'
import EditPermissionsDialog from '@/components/user/EditPermissionsDialog.vue'
import ChangeUserClassDialog from '@/components/user/ChangeUserClassDialog.vue'
import LockUnlockUserClassDialog from '@/components/user/LockUnlockUserClassDialog.vue'
import SetCustomTitleDialog from '@/components/user/SetCustomTitleDialog.vue'
import SendGiftDialog from '@/components/user/SendGiftDialog.vue'
import PasswordResetLinkDialog from '@/components/user/PasswordResetLinkDialog.vue'
import UserStaffNotes from '@/components/user/UserStaffNotes.vue'
import UserRegistrationIp from '@/components/user/UserRegistrationIp.vue'
import { bytesToReadable, formatNumber } from '@/services/helpers'
import {
  disableUserTwoFactorAuthentication,
  getAPIKeys,
  getMe,
  getUser,
  removeUserWarnings,
  type EditedUser,
  type InviteInfo,
  type PublicUser,
  type TitleGroupHierarchyLite,
  type TorrentClient,
  type User,
  type UserEarnedBadgeWithDetails,
  type UserWarning,
} from '@/services/api-schema'
import {
  categoryLabel,
  getNzbDownloadHistory,
  getNzbUploadHistory,
  searchNzbReleases,
  type ApiKeyWithLimits,
  type NzbDownloadHistoryRow,
  type NzbReleaseSummary,
} from '@/services/api/nzbService'
import UsernameEnriched from '@/components/user/UsernameEnriched.vue'

const torrentClients = ref<TorrentClient[]>([])
const user = ref<User | PublicUser | null>(null)
const uploadedTorrents = ref<TitleGroupHierarchyLite[]>([])
const snatchedTorrents = ref<TitleGroupHierarchyLite[]>([])
const earnedBadges = ref<UserEarnedBadgeWithDetails[]>([])
const inviteInfo = ref<InviteInfo | null>(null)
const userNzbUploads = ref<NzbReleaseSummary[]>([])
const ownNzbDownloads = ref<NzbDownloadHistoryRow[]>([])
const ownApiKeys = ref<ApiKeyWithLimits[]>([])
const siteName = config.site_name

const userStore = useUserStore()
const route = useRoute()
const { t, locale } = useI18n()
const pt = computed(() => locale.value === 'pt-BR')

const isOwnProfile = computed(() => user.value !== null && userStore.id === user.value.id)
const newznabBaseUrl = computed(() => `${window.location.origin}/api/newznab`)

const editableUser = computed<EditedUser>(() => ({
  avatar: user.value?.avatar ?? null,
  description: user.value?.description ?? '',
  email: user.value && 'email' in user.value ? (user.value.email ?? '') : '',
}))

const showTorrentClients = computed(() => {
  return userStore.id === parseInt(route.params.id.toString()) || userStore.permissions.includes('see_foreign_torrent_clients')
})

const apiKeysDialogVisible = ref(false)
const warnUserDialogVisible = ref(false)
const removeWarningDialogVisible = ref(false)
const editUserDialogVisible = ref(false)
const editPermissionsDialogVisible = ref(false)
const changeUserClassDialogVisible = ref(false)
const lockUnlockClassDialogVisible = ref(false)
const setCustomTitleDialogVisible = ref(false)
const sendGiftDialogVisible = ref(false)
const passwordResetLinkDialogVisible = ref(false)
const disableTwoFactorAuthenticationDialogVisible = ref(false)

const userEdited = (edited: EditedUser) => {
  if (user.value) {
    user.value = { ...user.value, ...edited }
  }
  editUserDialogVisible.value = false
}

const permissionsSaved = () => {
  editPermissionsDialogVisible.value = false
}

const userClassChanged = (className: string) => {
  if (user.value) {
    user.value.class_name = className
  }
  changeUserClassDialogVisible.value = false
}

const classLockChanged = (classLocked: boolean) => {
  if (user.value) {
    user.value.class_locked = classLocked
  }
  lockUnlockClassDialogVisible.value = false
}

const warningCreated = (warning: UserWarning) => {
  if (user.value) {
    user.value.warned = true
    if (warning.ban) {
      user.value.banned = true
    }
  }
  warnUserDialogVisible.value = false
}

const warningRemoved = () => {
  if (user.value) {
    user.value.warned = false
    user.value.banned = false
  }
  removeWarningDialogVisible.value = false
}

const customTitleChanged = (customTitle: string | null) => {
  if (user.value) {
    user.value.custom_title = customTitle
  }
  setCustomTitleDialogVisible.value = false
}

function loadNzbProfileData(targetId: number) {
  if (targetId === userStore.id) {
    getNzbUploadHistory(25, 0)
      .then((rows) => {
        userNzbUploads.value = rows
      })
      .catch(() => {
        userNzbUploads.value = []
      })
    getNzbDownloadHistory(25, 0)
      .then((rows) => {
        ownNzbDownloads.value = rows
      })
      .catch(() => {
        ownNzbDownloads.value = []
      })
    getAPIKeys()
      .then((keys) => {
        ownApiKeys.value = keys
      })
      .catch(() => {
        ownApiKeys.value = []
      })
  } else {
    ownNzbDownloads.value = []
    ownApiKeys.value = []
    searchNzbReleases({ limit: 100, offset: 0 })
      .then((res) => {
        userNzbUploads.value = res.items.filter((r) => r.uploaded_by_id === targetId && !r.uploaded_as_anonymous)
      })
      .catch(() => {
        userNzbUploads.value = []
      })
  }
}

const fetchUser = () => {
  const targetId = parseInt(route.params.id.toString())
  loadNzbProfileData(targetId)
  if (targetId === userStore.id) {
    getMe().then((profile) => {
      ;({
        torrent_clients: torrentClients.value,
        user: user.value,
        last_five_uploaded_torrents: uploadedTorrents.value,
        last_five_snatched_torrents: snatchedTorrents.value,
        earned_badges: earnedBadges.value,
      } = profile)
      inviteInfo.value = null
      userStore.setUser(profile.user)
      document.title = `${profile.user.username} - ${siteName}`
    })
  } else {
    getUser(targetId).then((profile) => {
      ;({
        torrent_clients: torrentClients.value,
        user: user.value,
        last_five_uploaded_torrents: uploadedTorrents.value,
        last_five_snatched_torrents: snatchedTorrents.value,
        earned_badges: earnedBadges.value,
      } = profile)
      inviteInfo.value = profile.invite_info ?? null
      document.title = `${user.value.username} - ${siteName}`
    })
  }
}

onMounted(() => {
  fetchUser()
})

watch(
  () => route.params.id,
  (_newId, oldId) => {
    if (oldId !== undefined) {
      fetchUser()
    }
  },
)

watch(apiKeysDialogVisible, (open) => {
  if (!open && isOwnProfile.value) {
    getAPIKeys()
      .then((keys) => {
        ownApiKeys.value = keys
      })
      .catch(() => {})
  }
})
</script>

<style scoped>
.profile-hero-card,
.profile-panel-card {
  padding: 1.35rem 1.5rem;
  border-radius: 0.95rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
}

.profile-hero-top {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 1rem;
}

.profile-eyebrow {
  display: inline-block;
  color: var(--color-primary);
  font-size: 0.75rem;
  font-weight: 700;
  letter-spacing: 0.08em;
}

.profile-name-row {
  margin-top: 0.25rem;
  font-size: 1.5rem;
  font-weight: 800;
}

.profile-custom-title {
  margin: 0.25rem 0 0;
  color: var(--color-secondary);
  font-size: 0.9rem;
  font-weight: 600;
}

.profile-actions-wrap {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.nzb-pill-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.45rem 0.9rem;
  border-radius: 0.55rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  font-size: 0.85rem;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;
}

.nzb-pill-btn:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.nzb-pill-btn.is-mint {
  background-color: var(--color-primary);
  border-color: var(--color-primary);
  color: var(--p-primary-contrast-color);
  font-weight: 700;
}

.staff-icon-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem;
}

.icon-chip {
  width: 2.1rem;
  height: 2.1rem;
  border-radius: 0.45rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-color);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  text-decoration: none;
  cursor: pointer;
}

.icon-chip:hover {
  border-color: var(--color-primary);
  color: var(--color-primary);
}

.profile-kpi-strip {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 1rem;
  margin-top: 1.5rem;
}

@media (width < 768px) {
  .profile-kpi-strip {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.kpi-box {
  padding: 0.85rem 1rem;
  border-radius: 0.7rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.kpi-label {
  color: var(--p-text-muted-color);
  font-size: 0.78rem;
  font-weight: 600;
}

.kpi-val {
  color: var(--p-text-color);
  font-size: 1.35rem;
  font-weight: 800;
}

.panel-mint-title {
  margin: 0 0 0.5rem;
  color: var(--color-primary);
  font-size: 1.2rem;
  font-weight: 700;
}

.panel-sub {
  color: var(--p-text-muted-color);
  font-size: 0.88rem;
}

.api-endpoint-box {
  padding: 0.85rem 1rem;
  border-radius: 0.65rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  font-size: 0.88rem;
}

.endpoint-label {
  color: var(--p-text-muted-color);
  margin-right: 0.5rem;
}

.api-endpoint-box > div {
  min-width: 0;
  max-width: 100%;
}
.endpoint-code {
  overflow-wrap: anywhere;
  color: var(--color-primary);
  font-weight: 600;
}

.empty-note {
  color: var(--p-text-muted-color);
  font-size: 0.92rem;
}

.empty-dashed-box {
  padding: 1.75rem 1rem;
  border-radius: 0.7rem;
  border: 1px dashed var(--color-border);
  background-color: var(--color-background-secondary);
  color: var(--p-text-muted-color);
  text-align: center;
  font-size: 0.9rem;
}

.nzb-rows-stack {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.nzb-profile-row {
  padding: 0.75rem 1rem;
  border-radius: 0.65rem;
  border: 1px solid var(--color-border);
  background-color: var(--color-background-secondary);
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.nzb-row-main {
  min-width: 0;
  flex: 1;
}

.nzb-row-link {
  color: var(--p-text-color);
  font-weight: 700;
  text-decoration: none;
  word-break: break-all;
}

.nzb-row-link:hover {
  color: var(--color-primary);
}

.nzb-row-tags {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-top: 0.25rem;
}

.mini-tag {
  padding: 0.1rem 0.45rem;
  border-radius: 0.35rem;
  background-color: color-mix(in srgb, var(--color-secondary) 16%, transparent);
  color: var(--color-secondary);
  font-size: 0.75rem;
  font-weight: 600;
}

.mini-muted {
  color: var(--p-text-muted-color);
  font-size: 0.8rem;
}

.nzb-row-date {
  color: var(--p-text-muted-color);
  font-size: 0.82rem;
}

.invite-info {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  .label {
    font-weight: bold;
  }
}
</style>
