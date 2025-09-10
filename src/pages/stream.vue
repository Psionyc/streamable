<template>
    <div class="min-h-screen p-6">
        <div class="grid grid-cols-4 gap-6">
            <!-- Main column -->
            <div class="flex flex-col col-span-3">
                <!-- Active image banner (banner aspect ratio) -->
                <div class="relative w-full bg-gray-900 rounded-2xl overflow-hidden aspect-[21/9]">
                    <img v-if="activeImage" :src="activeImage" alt="active"
                        class="absolute inset-0 w-full h-full object-cover" />
                    <div v-else class="absolute inset-0 bg-gradient-to-r from-cyan-400 to-blue-600 opacity-40"></div>
                </div>

                <!-- Bottom: audio sources row -->
                <div class="mt-6">
                    <div class="flex items-start gap-4 overflow-x-auto pb-2">
                        <!-- Add audio source button (9x16, plus, no text) -->
                        <button @click="addAudioSource"
                            class="relative aspect-[9/16] w-24 sm:w-28 md:w-32 rounded-xl bg-gradient-to-r from-cyan-400 to-blue-600 text-white flex items-center justify-center hover:opacity-90 transition">
                            <svg class="w-10 h-10" viewBox="0 0 24 24" fill="none" aria-hidden="true">
                                <path d="M12 5v14M5 12h14" stroke="white" stroke-width="2" stroke-linecap="round" />
                            </svg>
                        </button>

                        <!-- Audio source cards (9x16) -->
                        <AudioSourceCard v-for="s in audioSources" :key="s.id" />
                    </div>
                </div>
            </div>

            <!-- Side panel -->
            <div class="flex flex-col gap-4 col-span-1">
                <!-- Add images (plus buttons) -->
                <div class="relative">
                    <button @click="triggerImagePick"
                        class="relative w-full aspect-video rounded-xl overflow-hidden bg-gray-800 cursor-pointer text-white flex items-center justify-center hover:bg-gray-700 transition">
                        <svg class="w-10 h-10 opacity-80" viewBox="0 0 24 24" fill="none" aria-hidden="true">
                            <path d="M12 5v14M5 12h14" stroke="white" stroke-width="2" stroke-linecap="round" />
                        </svg>
                    </button>
                    <input ref="imageInput" type="file" accept="image/*" multiple class="hidden"
                        @change="onImagesPicked" />
                </div>

                <!-- Images list (double click to set active) -->
                <div class="flex-1 overflow-auto space-y-4 p-2">
                    <div v-for="(img, idx) in images" :key="img"
                        :class="['relative w-full aspect-video rounded-xl bg-gray-800 cursor-pointer', img === activeImage ? 'ring-2 ring-blue-500 ring-offset-2 ring-offset-gray-900' : '']"
                        @dblclick="setActive(img)">
                        <div class="absolute inset-0 rounded-xl overflow-hidden">
                            <img :src="img" alt="" class="w-full h-full object-cover" />
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref, onBeforeUnmount } from 'vue'
import AudioSourceCard from '../components/AudioSourceCard.vue'

type AudioSource = { id: number }

const audioSources = ref<AudioSource[]>([])
function addAudioSource() {
    audioSources.value.push({ id: Date.now() + Math.random() })
}

const images = ref<string[]>([])
const activeImage = ref<string>('')
const imageInput = ref<HTMLInputElement | null>(null)

function triggerImagePick() {
    imageInput.value?.click()
}

function onImagesPicked(e: Event) {
    const files = (e.target as HTMLInputElement).files
    if (!files) return
    for (const f of Array.from(files)) {
        const url = URL.createObjectURL(f)
        images.value.unshift(url)
        if (!activeImage.value) activeImage.value = url
    }
    if (imageInput.value) imageInput.value.value = ''
}

function setActive(img: string) {
    activeImage.value = img
}

onBeforeUnmount(() => {
    for (const url of images.value) {
        URL.revokeObjectURL(url)
    }
})
</script>

<style scoped></style>