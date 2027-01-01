<template>
  <Form
    v-if="componentReady"
    class="donation-dialog"
    :initialValues="{ amount: donation.amount, note: donation.note, donated_at: donatedAtDate }"
    :resolver="resolver"
    @submit="save"
    validateOnSubmit
    :validateOnValueUpdate="false"
    validateOnBlur
  >
    <FloatLabel>
      <InputNumber v-model="donation.amount" name="amount" :min="0" :minFractionDigits="2" :maxFractionDigits="2" />
      <label>{{ t('donation.amount') }}</label>
    </FloatLabel>

    <div>
      <FloatLabel>
        <UserSearchBar
          v-model="donorUsername"
          placeholder=""
          :initialValue="donorUsername"
          :clearInputOnSelect="false"
          :clickableUserLink="false"
          @userSelected="onDonorSelected"
        />
        <label>{{ t('donation.donated_by') }}</label>
      </FloatLabel>
      <Message v-if="donorError" severity="error" size="small" variant="simple">
        {{ t('donation.donor_required') }}
      </Message>
    </div>

    <FloatLabel>
      <DatePicker v-model="donatedAtDate" name="donated_at" showTime hourFormat="24" />
      <label>{{ t('donation.donated_at') }}</label>
    </FloatLabel>

    <FloatLabel>
      <Textarea v-model="donation.note" name="note" rows="5" />
      <label>{{ t('donation.note') }}</label>
    </FloatLabel>

    <div class="text-center mt-5">
      <Button :label="t('general.confirm')" size="small" :loading="loading" type="submit" />
    </div>
  </Form>
</template>

<script setup lang="ts">
import { FloatLabel, InputNumber, Textarea, Button, DatePicker, Message } from 'primevue'
import { Form, type FormSubmitEvent } from '@primevue/forms'
import { ref, onMounted, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { createDonation, editDonation, type DonationSearchResult, type UserLite, type UserCreatedDonation, type Donation } from '@/services/api-schema'
import { showToast } from '@/main'
import UserSearchBar from '@/components/user/UserSearchBar.vue'

const { t } = useI18n()

const props = defineProps<{
  initialDonation?: DonationSearchResult
}>()

const emit = defineEmits<{
  created: [Donation]
  edited: [Donation]
}>()

const donation = ref<UserCreatedDonation>({
  amount: 0,
  donated_by_id: 0,
  donated_at: null,
  note: null,
})

const componentReady = ref(false)
const donorError = ref(false)
const selectedName = ref('')
const donorUsername = ref('')
const donatedAtDate = ref<Date | null>(null)
const loading = ref(false)
const isEditMode = computed(() => !!props.initialDonation)

const onDonorSelected = (user: UserLite) => {
  donorError.value = false
  selectedName.value = user.username
  donation.value.donated_by_id = user.id
}

const resolver = () => {
  const errors: Partial<Record<'donorName', { message: string }[]>> = {}

  donorError.value = !donation.value.donated_by_id || selectedName.value !== donorUsername.value
  if (donorError.value) {
    errors.donorName = [{ message: t('donation.donor_required') }]
  }

  return { errors }
}

const save = async ({ valid }: FormSubmitEvent) => {
  if (!valid || donorError.value) return

  loading.value = true

  if (isEditMode.value && props.initialDonation) {
    const donatedAt = donatedAtDate.value ? donatedAtDate.value.toISOString() : new Date().toISOString()
    editDonation({
      id: props.initialDonation.id,
      amount: donation.value.amount,
      donated_by_id: donation.value.donated_by_id,
      donated_at: donatedAt,
      note: donation.value.note,
    })
      .then((data) => {
        showToast('', t('donation.donation_edited_success'), 'success', 2000)
        emit('edited', data)
      })
      .finally(() => {
        loading.value = false
      })
  } else {
    createDonation({ ...donation.value, donated_at: donatedAtDate.value?.toISOString() ?? null })
      .then((data) => {
        showToast('', t('donation.donation_created_success'), 'success', 2000)
        emit('created', data)
      })
      .finally(() => {
        loading.value = false
      })
  }
}

onMounted(() => {
  if (props.initialDonation) {
    donation.value = {
      amount: props.initialDonation.amount,
      donated_by_id: props.initialDonation.donated_by_id,
      donated_at: props.initialDonation.donated_at,
      note: props.initialDonation.note,
    }
    selectedName.value = props.initialDonation.donated_by.username
    donorUsername.value = props.initialDonation.donated_by.username
    donatedAtDate.value = new Date(props.initialDonation.donated_at)
  }
  componentReady.value = true
})
</script>

<style scoped>
.donation-dialog {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}
</style>
