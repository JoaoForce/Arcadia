<template>
  <ContentContainer id="torrent-request-details">
    <table>
      <tbody>
        <tr v-for="[requirement, value] in requirements" :key="requirement">
          <td class="name">{{ t(`torrent_request.acceptable_${requirement}`) }}</td>
          <td class="value">
            {{ (Array.isArray(value) ? value.join(', ') : value) || t('general.any') }}
          </td>
        </tr>
      </tbody>
      <tbody class="extra-info">
        <tr>
          <td class="name">{{ t('torrent_request.bounty') }}</td>
          <td class="value">
            <template v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.Upload)">
              {{ bytesToReadable(votes.reduce((sum, vote) => sum + vote.bounty_upload, 0)) }}
            </template>
            <template v-if="publicArcadiaSettings.torrent_request_vote_currencies.length === 2"> + </template>
            <template v-if="publicArcadiaSettings.torrent_request_vote_currencies.includes(TorrentRequestVoteCurrency.BonusPoints)">
              {{
                formatBp(
                  votes.reduce((sum, vote) => sum + vote.bounty_bonus_points, 0),
                  publicArcadiaSettings.bonus_points_decimal_places,
                )
              }}
              {{ publicArcadiaSettings.bonus_points_alias }}
            </template>
            <span class="votes-amount">({{ votes.length }} {{ t('torrent_request.vote', votes.length) }})</span>
          </td>
        </tr>
      </tbody>
    </table>
    <div v-if="torrentRequest.filled_at" class="filled-info">
      <RouterLink v-if="torrentRequest.filled_by_nzb_id" :to="'/nzb/' + torrentRequest.filled_by_nzb_id"
        >{{ t('torrent_request.filled') }} · NZB #{{ torrentRequest.filled_by_nzb_id }}</RouterLink
      >
      <RouterLink v-else :to="`/torrent/${torrentRequest.filled_by_torrent_id}`">{{ t('torrent_request.filled') }}</RouterLink>
      <span><TimeAgo :date="torrentRequest.filled_at!" /> {{ t('general.by') }} <UsernameEnriched :user="filledByUser" /></span>
    </div>
    <template v-else>
      <div class="new-vote">
        <span class="font-bold">{{ t('torrent_request.new_vote') }}</span>
        <TorrentRequestVoteInputs showVoteBtn @vote="vote" :loading="newVoteLoading" />
      </div>
      <p v-if="moderatedFields.length" role="status" class="request-note">{{ t('communityUi.moderated_criteria', [moderatedFields.join(', ')]) }}</p>
      <form class="fill-request" @submit.prevent="fill">
        <label for="request-release" class="font-bold">{{ t('torrent_request.fill_request') }}</label>
        <InputText
          id="request-release"
          v-model.trim="fillLink"
          required
          :placeholder="legacyTracker ? t('torrent.permalink') : t('communityUi.nzb_link')"
          size="small"
        />
        <Button type="submit" :label="t('torrent_request.fill')" :loading="fillLoading" :disabled="!fillLink" size="small" />
      </form>
      <p v-if="!legacyTracker" class="request-note">{{ t('communityUi.request_note') }}</p>
    </template>
  </ContentContainer>
</template>

<script lang="ts" setup>
import { useRoute } from 'vue-router'
import { moderatedNzbCriteria, parseReleaseId } from '@/services/requestRelease'
import { legacyTracker } from '@/services/legacy'
import ContentContainer from '../ContentContainer.vue'
import { useI18n } from 'vue-i18n'
import { ref, computed } from 'vue'
import { bytesToReadable, formatBp } from '@/services/helpers'
import { useUserStore } from '@/stores/user'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'
import { showToast } from '@/main'
import TorrentRequestVoteInputs from './TorrentRequestVoteInputs.vue'
import InputText from 'primevue/inputtext'
import Button from 'primevue/button'
import {
  createTorrentRequestVote,
  fillTorrentRequest,
  TorrentRequestVoteCurrency,
  type TorrentRequest,
  type TorrentRequestVote,
  type TorrentRequestVoteHierarchy,
  type UserCreatedTorrentRequestVote,
  type UserLite,
} from '@/services/api-schema'
import UsernameEnriched from '../user/UsernameEnriched.vue'
import TimeAgo from '../TimeAgo.vue'

const { t } = useI18n()

// the media attributes are only listed when the request's media kind has them, the book format only for books
const requirements = computed(() => {
  const values: Record<string, unknown> = { ...props.torrentRequest, ...props.torrentRequest.media }
  return [
    'book_format',
    'release_group',
    'languages',
    'subtitle_languages',
    'audio_bitrate_sampling',
    'audio_channels',
    'audio_codec',
    'container',
    'edition_name',
    'features',
    'source',
    'video_codec',
    'video_resolution',
  ]
    .filter((requirement) => (requirement === 'book_format' ? values.book_format : requirement in values))
    .map((requirement) => [requirement, values[requirement]] as const)
})

const props = defineProps<{
  torrentRequest: TorrentRequest
  filledByUser?: UserLite | null
  votes: TorrentRequestVote[]
}>()

const emit = defineEmits<{
  voted: [TorrentRequestVoteHierarchy]
  filled: [number, boolean]
}>()

const moderatedFields = computed(() =>
  legacyTracker ? [] : moderatedNzbCriteria({ ...props.torrentRequest.media }).map((key) => t('torrent_request.acceptable_' + key)),
)
const userStore = useUserStore()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()
const newVoteLoading = ref(false)
const route = useRoute()
const fillLink = ref(!legacyTracker && typeof route.query.nzb === 'string' ? route.query.nzb : '')
const fillLoading = ref(false)

const vote = async (newVote: UserCreatedTorrentRequestVote) => {
  newVoteLoading.value = true

  createTorrentRequestVote({ ...newVote, torrent_request_id: props.torrentRequest.id })
    .then((castedVote) => {
      emit('voted', { ...castedVote, created_by: userStore })
      userStore.uploaded -= castedVote.bounty_upload
      userStore.bonus_points -= castedVote.bounty_bonus_points
      showToast('', t('torrent_request.vote_successful'), 'success', 3000, true, 'tr')
    })
    .finally(() => (newVoteLoading.value = false))
}

const fill = () => {
  if (fillLoading.value) return
  const releaseId = parseReleaseId(fillLink.value, window.location.origin, legacyTracker)
  if (!releaseId) {
    showToast('', t('torrent_request.invalid_fill_link'), 'error', 3000, true, 'tr')
    return
  }

  fillLoading.value = true
  fillTorrentRequest({ ...(legacyTracker ? { torrent_id: releaseId } : { nzb_id: releaseId }), torrent_request_id: props.torrentRequest.id })
    .then((data) => {
      showToast('', t('torrent_request.fill_successful'), 'success', 3000, true, 'tr')
      emit('filled', releaseId, data.filler_is_uploader)
    })
    .finally(() => (fillLoading.value = false))
}
</script>
<style scoped>
.request-note {
  color: var(--p-text-muted-color);
  line-height: 1.5;
}
table {
  width: 100%;
  overflow-wrap: anywhere;
  .name {
    vertical-align: middle;
    text-align: right;
    padding-right: 5px;
    font-weight: bold;
  }
  .value {
    text-align: left;
  }
}
.votes-amount {
  margin-left: 0.25rem;
  font-size: 0.9em;
}
.new-vote {
  margin-top: 2rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
}
.fill-request input {
  min-width: 0;
  flex: 1 1 15rem;
}
.fill-request {
  margin-top: 1rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
.filled-info {
  margin-top: 2rem;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
</style>
