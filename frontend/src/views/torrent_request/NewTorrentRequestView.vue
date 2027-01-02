<template>
  <div class="flex flex-column gap-3">
    <div class="title">{{ t('torrent_request.new_request') }}</div>
    <Accordion :value="titleGroupAccordionValue">
      <AccordionPanel value="0" :disabled="titleGroupDisabled">
        <AccordionHeader>
          <div class="flex">
            {{ t('title_group.title') }}
            <div v-if="titleGroupStore.id !== 0" class="flex">
              :<TitleGroupSlimHeader bold class="ml-1" :titleGroup="titleGroupStore" :affiliatedArtists="[]" />
            </div>
          </div>
        </AccordionHeader>
        <AccordionContent>
          <CreateOrSelectTitleGroup v-if="uploadInfo" :uploadInfo @done="titleGroupDone" />
        </AccordionContent>
      </AccordionPanel>
    </Accordion>
    <Accordion :value="torrentAccordionValue">
      <AccordionPanel value="0">
        <AccordionHeader>{{ t('torrent_request.requirement', 2) }}</AccordionHeader>
        <AccordionContent>
          <CreateOrEditTorrentRequest @done="torrentRequestDone" />
        </AccordionContent>
      </AccordionPanel>
    </Accordion>
  </div>
</template>
<script setup lang="ts">
import { ref } from 'vue'
import Accordion from 'primevue/accordion'
import AccordionPanel from 'primevue/accordionpanel'
import AccordionHeader from 'primevue/accordionheader'
import AccordionContent from 'primevue/accordioncontent'
import { useTitleGroupStore } from '@/stores/titleGroup'
import { useI18n } from 'vue-i18n'
import TitleGroupSlimHeader from '@/components/title_group/TitleGroupSlimHeader.vue'
import { onMounted } from 'vue'
import CreateOrSelectTitleGroup from '@/components/title_group/CreateOrSelectTitleGroup.vue'
import CreateOrEditTorrentRequest from '@/components/torrent_request/CreateOrEditTorrentRequest.vue'
import { useRoute, useRouter } from 'vue-router'
import { onUnmounted } from 'vue'
import { getTitleGroup, getUploadInformation, type TitleGroup, type TitleGroupLite, type TorrentRequest, type UploadInformation } from '@/services/api-schema'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const titleGroupStore = ref(useTitleGroupStore())
const uploadInfo = ref<UploadInformation>()

const titleGroupAccordionValue = ref('0')
const titleGroupDisabled = ref(false)
const torrentAccordionValue = ref('0')

const titleGroupDone = (titleGroup?: TitleGroup | TitleGroupLite) => {
  titleGroupAccordionValue.value = ''
  titleGroupDisabled.value = true
  if (titleGroup) {
    titleGroupStore.value.id = titleGroup.id
    titleGroupStore.value.content_type = titleGroup.content_type
    titleGroupStore.value.name = titleGroup.name
    titleGroupStore.value.original_release_date = titleGroup.original_release_date
  }
}

const torrentRequestDone = (torrentRequest: TorrentRequest) => {
  router.push(`/requests/${torrentRequest.id}`)
}

// the store is used to autofill some steps if the user comes from an existing title group
onMounted(() => {
  if (titleGroupStore.value.id !== 0) {
    titleGroupDone()
  } else {
    const rawId = typeof route.query.title_group_id === 'string' ? route.query.title_group_id.trim() : ''
    if (/^[1-9]\d*$/.test(rawId)) {
      const tgId = Number.parseInt(rawId, 10)
      getTitleGroup(tgId)
        .then((data) => {
          titleGroupDone(data.title_group)
        })
        .catch(() => {})
    }
  }
  getUploadInformation().then((data) => {
    uploadInfo.value = data
  })
})
onUnmounted(() => {
  titleGroupStore.value.$reset()
})
</script>

<style scoped>
.title {
  color: var(--color-primary);
}
</style>
