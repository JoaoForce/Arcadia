<template>
  <div class="edit-permissions">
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
      <label>{{ t('user.manage_permissions') }}</label>
    </FloatLabel>
    <Button :label="t('general.save')" size="small" :loading @click="savePermissions()" class="mt-3" />
  </div>
</template>

<script setup lang="ts">
import { visibleSetting, mergeSettings } from '@/services/legacy'
import { showToast } from '@/main'
import { editUserPermissions, getUserPermissions, UserPermission, type UpdatedUserPermissions } from '@/services/api-schema'
import { FloatLabel, MultiSelect } from 'primevue'
import Button from 'primevue/button'
import { ref, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

const props = defineProps<{
  userId: number
}>()

const selectedPermissions = ref<Array<UserPermission>>([])
const loading = ref(true)

const editablePermissions = computed({
  get: () => selectedPermissions.value.filter(visibleSetting),
  set: (value: UserPermission[]) => {
    selectedPermissions.value = mergeSettings(selectedPermissions.value, value)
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

const emit = defineEmits<{
  saved: []
}>()

onMounted(() => {
  getUserPermissions(props.userId).then((permissions) => {
    selectedPermissions.value = permissions
    loading.value = false
  })
})

const savePermissions = () => {
  if (loading.value) return
  loading.value = true
  const updatedPermissions: UpdatedUserPermissions = {
    permissions: selectedPermissions.value,
  }
  editUserPermissions({
    id: props.userId,
    UpdatedUserPermissions: updatedPermissions,
  })
    .then(() => {
      showToast('Success', t('user.profile_edited_success'), 'success', 4000)
      emit('saved')
    })
    .finally(() => (loading.value = false))
}
</script>

<style scoped>
.edit-permissions {
  width: min(80vw, 58rem);
  max-width: 100%;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: stretch;
}
.permissions-select {
  min-width: 0;
  width: 100%;
}
.permissions-select :deep(.p-multiselect-label) {
  display: flex;
  flex-wrap: wrap;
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
