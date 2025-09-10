<template>
    <div v-if="modelValue" class="fixed inset-0 z-50">
        <!-- Dark overlay -->
        <div class="absolute inset-0 bg-black/70" @click="onOverlayClick"></div>

        <!-- Modal panel -->
        <div class="relative h-full w-full flex items-center justify-center p-4">
            <div class="w-full max-w-xl rounded-2xl bg-[#141414] shadow-xl border border-white/10 p-6">
                <header class="mb-6">
                    <h2 class="text-xl font-semibold text-white">Create Stream</h2>
                    <p class="text-xs text-gray-400 mt-1">Set a name, date, and thumbnail.</p>
                </header>

                <form @submit.prevent="submit" class="space-y-5">
                    <!-- Drag & Drop Thumbnail -->
                    <div class="relative border-2 border-dashed rounded-xl p-6 text-center cursor-pointer select-none"
                        :class="dragging ? 'border-cyan-400/70 bg-cyan-400/5' : 'border-white/15 bg-white/5 hover:bg-white/10'"
                        @dragover.prevent="dragging = true" @dragleave.prevent="dragging = false" @drop.prevent="onDrop"
                        @click="openFilePicker">
                        <input ref="fileInput" type="file" accept="image/*" class="hidden" @change="onFileChange" />

                        <div v-if="previewUrl" class="relative">
                            <img :src="previewUrl" alt="Thumbnail preview"
                                class="mx-auto max-h-56 rounded-lg object-contain" />
                            <button type="button" @click.stop="clearFile"
                                class="absolute top-2 right-2 text-xs px-2 py-1 rounded-md bg-white/10 text-white hover:bg-white/20">
                                Remove
                            </button>
                        </div>

                        <div v-else class="flex flex-col items-center justify-center gap-2 text-gray-300">
                            <svg class="w-10 h-10 text-white/70" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                                    d="M12 4v16m8-8H4" />
                            </svg>
                            <p class="text-sm">Drag & drop thumbnail here, or <span class="text-cyan-400">click to
                                    browse</span></p>
                            <p class="text-[11px] text-gray-500">PNG, JPG up to ~5MB</p>
                        </div>
                    </div>

                    <!-- Name -->
                    <div>
                        <label class="block text-sm text-gray-300 mb-1" for="name">Name</label>
                        <input id="name" v-model="name" required placeholder="My Stream Title"
                            class="w-full rounded-lg bg-white/5 border border-white/10 px-3 py-3 text-white placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/50" />
                    </div>

                    <!-- Date -->
                    <div>
                        <label class="block text-sm text-gray-300 mb-1" for="date">Date</label>
                        <input id="date" type="date" v-model="date" required
                            class="w-full rounded-lg bg-white/5 border border-white/10 px-3 py-3 text-white placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/50" />
                    </div>

                    <!-- Actions -->
                    <div class="flex items-center justify-end gap-3 pt-2">
                        <button type="button" @click="close"
                            class="px-4 py-2 rounded-lg bg-white/5 text-gray-300 hover:bg-white/10">
                            Cancel
                        </button>
                        <button type="submit"
                            class="px-5 py-2.5 rounded-lg text-white font-semibold bg-gradient-to-r from-cyan-400 to-blue-600 shadow-md hover:shadow-lg focus:outline-none focus:ring-2 focus:ring-cyan-400/50">
                            Create
                        </button>
                    </div>
                </form>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref, watch, onBeforeUnmount } from 'vue'

interface EmitPayload {
    name: string
    date: string
    file: File | null
}

const props = defineProps<{
    modelValue: boolean
    closeOnOverlay?: boolean
}>()

const emit = defineEmits<{
    (e: 'update:modelValue', v: boolean): void
    (e: 'create', payload: EmitPayload): void
}>()

const name = ref('')
const date = ref('')
const file = ref<File | null>(null)
const previewUrl = ref<string | null>(null)
const dragging = ref(false)
const fileInput = ref<HTMLInputElement | null>(null)

function openFilePicker() {
    fileInput.value?.click()
}

function onFileChange(e: Event) {
    const target = e.target as HTMLInputElement
    if (!target.files || !target.files[0]) return
    setFile(target.files[0])
}

function onDrop(e: DragEvent) {
    dragging.value = false
    const f = e.dataTransfer?.files?.[0]
    if (f) setFile(f)
}

function setFile(f: File) {
    file.value = f
    if (previewUrl.value) URL.revokeObjectURL(previewUrl.value)
    previewUrl.value = URL.createObjectURL(f)
}

function clearFile() {
    file.value = null
    if (previewUrl.value) URL.revokeObjectURL(previewUrl.value)
    previewUrl.value = null
}

function submit() {
    emit('create', { name: name.value, date: date.value, file: file.value })
    close()
}

function close() {
    emit('update:modelValue', false)
}

function onOverlayClick() {
    if (props.closeOnOverlay !== false) close()
}

watch(() => props.modelValue, (open) => {
    if (open) document.body.style.overflow = 'hidden'
    else document.body.style.overflow = ''
})

onBeforeUnmount(() => {
    if (previewUrl.value) URL.revokeObjectURL(previewUrl.value)
    document.body.style.overflow = ''
})
</script>

<style scoped></style>