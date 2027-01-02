<template>
  <div class="user-class-dialog">
    <FloatLabel>
      <InputText name="name" v-model="userClass.name" />
      <label>{{ t('general.name') }}</label>
    </FloatLabel>
    <FloatLabel style="width: 100%">
      <Select
        v-model="userClass.previous_user_class"
        :options="availableClasses.filter((userClass) => userClass.name !== initialUserClass?.name)"
        size="small"
        optionLabel="name"
        optionValue="name"
        class="w-full"
      />
      <label>{{ t('user_class.previous_user_class') }}</label>
    </FloatLabel>
    <div class="checkbox-group">
      <div class="checkbox-item">
        <Checkbox v-model="userClass.automatic_promotion" :binary="true" inputId="automatic_promotion" />
        <label for="automatic_promotion">{{ t('user_class.automatic_promotion') }}</label>
      </div>
      <div class="checkbox-item">
        <Checkbox v-model="userClass.automatic_demotion" :binary="true" inputId="automatic_demotion" />
        <label for="automatic_demotion">{{ t('user_class.automatic_demotion') }}</label>
      </div>
      <div class="checkbox-item">
        <Checkbox v-model="userClass.promotion_allowed_while_warned" :binary="true" inputId="promotion_allowed_while_warned" />
        <label for="promotion_allowed_while_warned">{{ t('user_class.promotion_allowed_while_warned') }}</label>
      </div>
    </div>

    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.max_snatches_per_day" name="max_snatches_per_day" :min="0" />
      <label>{{ t('user_class.max_snatches_per_day') }}</label>
    </FloatLabel>
    <FloatLabel>
      <InputNumber v-model="displayPromotionCostBonusPoints" name="promotion_cost_bonus_points" :min="0" :step="1" size="small" />
      <label>{{ t('user_class.promotion_cost') }} ({{ publicArcadiaSettings.bonus_points_alias }})</label>
    </FloatLabel>

    <h3>{{ t('user_class.requirements') }}</h3>

    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.required_uploaded" name="required_uploaded" :min="0" />
      <label>{{ t('user_class.required_uploaded') }}</label>
    </FloatLabel>
    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.required_downloaded" name="required_downloaded" :min="0" />
      <label>{{ t('user_class.required_downloaded') }}</label>
    </FloatLabel>
    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.required_ratio" name="required_ratio" :min="0" :minFractionDigits="2" :maxFractionDigits="2" />
      <label>{{ t('user_class.required_ratio') }}</label>
    </FloatLabel>
    <FloatLabel>
      <InputNumber v-model="userClass.required_account_age_in_days" name="required_account_age_in_days" :min="0" />
      <label>{{ t('user_class.required_account_age_in_days') }}</label>
    </FloatLabel>
    <FloatLabel>
      <InputNumber v-model="userClass.required_forum_posts" name="required_forum_posts" :min="0" />
      <label>{{ t('user_class.required_forum_posts') }}</label>
    </FloatLabel>
    <FloatLabel>
      <InputNumber v-model="userClass.required_forum_posts_in_unique_threads" name="required_forum_posts_in_unique_threads" :min="0" />
      <label>{{ t('user_class.required_forum_posts_in_unique_threads') }}</label>
    </FloatLabel>
    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.required_torrent_uploads" name="required_torrent_uploads" :min="0" />
      <label>{{ t('user_class.required_torrent_uploads') }}</label>
    </FloatLabel>
    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.required_torrent_uploads_in_unique_title_groups" name="required_torrent_uploads_in_unique_title_groups" :min="0" />
      <label>{{ t('user_class.required_torrent_uploads_in_unique_title_groups') }}</label>
    </FloatLabel>
    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.required_torrent_snatched" name="required_torrent_snatched" :min="0" />
      <label>{{ t('user_class.required_torrent_snatched') }}</label>
    </FloatLabel>
    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.required_seeding_size" name="required_seeding_size" :min="0" />
      <label>{{ t('user_class.required_seeding_size') }}</label>
    </FloatLabel>
    <FloatLabel v-if="legacyTracker">
      <InputNumber v-model="userClass.required_average_seeding_time_in_hours" name="required_average_seeding_time_in_hours" :min="0" />
      <label>{{ t('user_class.required_average_seeding_time_in_hours') }}</label>
    </FloatLabel>
    <FloatLabel>
      <InputNumber v-model="userClass.required_title_group_comments" name="required_title_group_comments" :min="0" />
      <label>{{ t('user_class.required_title_group_comments') }}</label>
    </FloatLabel>
    <h3 class="mt-5">{{ t('user_class.new_permissions') }}</h3>
    <FloatLabel>
      <MultiSelect
        v-model="editablePermissions"
        :options="allPermissions"
        optionLabel="label"
        optionValue="value"
        class="permissions-select"
        display="chip"
        filter
      />
      <label>{{ t('user_class.new_permissions') }}</label>
    </FloatLabel>

    <div class="text-center mt-5">
      <Button :label="t('general.confirm')" size="small" :loading="loading" @click="save()" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { FloatLabel, InputText, InputNumber, Checkbox, MultiSelect, Button, Select } from 'primevue'
import { ref, onMounted, computed, toRaw } from 'vue'
import { useI18n } from 'vue-i18n'
import { rawToDisplayBp, displayToRawBp } from '@/services/helpers'
import { createUserClass, editUserClass, UserPermission, type UserClass, type UserCreatedUserClass } from '@/services/api-schema'
import { visibleSetting, mergeSettings, legacyTracker } from '@/services/legacy'
import { showToast } from '@/main'
import { usePublicArcadiaSettingsStore } from '@/stores/publicArcadiaSettings'

const { t } = useI18n()
const publicArcadiaSettings = usePublicArcadiaSettingsStore()

const props = defineProps<{
  initialUserClass?: UserClass
  availableClasses: UserClass[]
}>()

const emit = defineEmits<{
  done: [UserClass]
}>()

const userClass = ref<UserCreatedUserClass>({
  name: '',
  automatic_promotion: false,
  automatic_demotion: false,
  promotion_allowed_while_warned: false,
  new_permissions: [],
  previous_user_class: null,
  max_snatches_per_day: null,
  promotion_cost_bonus_points: 0,
  required_uploaded: 0,
  required_downloaded: 0,
  required_ratio: 0,
  required_account_age_in_days: 0,
  required_forum_posts: 0,
  required_forum_posts_in_unique_threads: 0,
  required_torrent_uploads: 0,
  required_torrent_uploads_in_unique_title_groups: 0,
  required_torrent_snatched: 0,
  required_seeding_size: 0,
  required_average_seeding_time_in_hours: 0,
  required_title_group_comments: 0,
})

const displayPromotionCostBonusPoints = computed({
  get: () => rawToDisplayBp(userClass.value.promotion_cost_bonus_points, publicArcadiaSettings.bonus_points_decimal_places),
  set: (value: number) => {
    userClass.value.promotion_cost_bonus_points = displayToRawBp(value, publicArcadiaSettings.bonus_points_decimal_places)
  },
})

const loading = ref(false)
const isEditMode = computed(() => !!props.initialUserClass)

const editablePermissions = computed({
  get: () => userClass.value.new_permissions.filter(visibleSetting),
  set: (value: UserPermission[]) => {
    userClass.value.new_permissions = mergeSettings(userClass.value.new_permissions, value)
  },
})

const allPermissions = computed(() =>
  Object.values(UserPermission)
    .filter(visibleSetting)
    .map((permission) => ({
      value: permission,
      label: t(`user_permissions.${permission}`),
    })),
)

const save = () => {
  loading.value = true
  const savedUserClass = props.initialUserClass
    ? editUserClass({ name: props.initialUserClass.name, EditedUserClass: userClass.value })
    : createUserClass(userClass.value)
  savedUserClass
    .then((result) => {
      showToast('Success', t(isEditMode.value ? 'user_class.user_class_edited_success' : 'user_class.user_class_created_success'), 'success', 4000)
      emit('done', result)
    })
    .finally(() => (loading.value = false))
}

onMounted(() => {
  if (props.initialUserClass) {
    userClass.value = structuredClone(toRaw(props.initialUserClass))
  }
})
</script>

<style scoped>
.user-class-dialog {
  width: min(48rem, 80vw);
  max-width: 800px;
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.checkbox-group {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  margin-bottom: 1rem;
}

.checkbox-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.checkbox-item label {
  cursor: pointer;
  user-select: none;
}

.permissions-select {
  width: 100%;
  min-width: 0;
}

.permissions-select :deep(.p-multiselect-label) {
  display: flex;
  flex-wrap: wrap;
}

.user-class-dialog :deep(.p-floatlabel) {
  display: flex;
  flex-direction: column;
  min-width: 0;
}
.user-class-dialog :deep(.p-floatlabel > label) {
  position: static;
  order: -1;
  white-space: normal;
  transform: none;
  line-height: 1.4;
  margin: 0;
  margin-bottom: 0.5rem;
}
.user-class-dialog :deep(.p-inputtext) {
  min-width: 0;
  width: 100%;
}
h3 {
  margin: 0;
  font-size: 1.2rem;
}
.permissions-select :deep(.p-chip) {
  min-width: 0;
  max-width: 100%;
  white-space: normal;
  overflow-wrap: anywhere;
}
.permissions-select :deep(.p-chip-label) {
  min-width: 0;
  white-space: normal;
}
.permissions-select :deep(.p-chip-remove-icon) {
  flex-shrink: 0;
}
</style>
