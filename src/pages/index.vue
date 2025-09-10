<template>
    <div class="min-h-screen  p-6">
        <!-- Create New Stream Button - Full Width -->
        <div class="mb-8">
            <button
                class="w-full py-8 bg-gradient-to-r from-cyan-400 to-blue-600 text-white font-semibold text-xl rounded-2xl shadow-lg hover:shadow-xl transition-all duration-300 transform hover:scale-[1.02] focus:outline-none focus:ring-2 focus:ring-cyan-400/50 inline-flex items-center justify-center gap-4"
                @click="openModal = true"
            >
                <span
                    class="inline-flex items-center justify-center w-10 h-10 rounded-full bg-white/20 border border-white/30">
                    <svg class="w-6 h-6" viewBox="0 0 24 24" fill="none" aria-hidden="true">
                        <path d="M12 5v14M5 12h14" stroke="white" stroke-width="2" stroke-linecap="round" />
                    </svg>
                </span>
                Create Stream
            </button>
        </div>

        <!-- Subtle section label -->
        <p class="text-xs text-gray-400 mb-3">Upcoming streams</p>

        <!-- Streams Grid -->
        <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 2xl:grid-cols-6 gap-4">
            <StreamCard v-for="stream in streams" :key="stream.id" :name="stream.name" :date="stream.date"
                :thumbnail="stream.thumbnail" :status="stream.status" />
        </div>

        <!-- Create Stream Modal -->
        <CreateStreamModal v-model="openModal" @create="handleCreate" />
    </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import StreamCard from '../components/StreamCard.vue'
import CreateStreamModal from '../components/index/CreateStreamModal.vue'

type StreamStatus = 'LIVE' | 'ENDED' | 'UPCOMING'

type Stream = { id: number; name: string; date: string; thumbnail?: string; status: StreamStatus }

const streams = ref<Stream[]>([
    { id: 1, name: 'Gaming Highlights', date: '2024-01-15', status: 'ENDED' },
    { id: 2, name: 'Cooking Tutorial', date: '2024-01-18', status: 'ENDED' },
    { id: 3, name: 'Music Mix', date: '2024-01-20', status: 'UPCOMING' },
    { id: 4, name: 'Tech Review', date: '2024-01-22', status: 'UPCOMING' },
    { id: 5, name: 'Art Timelapse', date: '2024-01-25', status: 'ENDED' },
    { id: 6, name: 'Travel Vlog', date: '2024-01-28', status: 'LIVE' },
    { id: 7, name: 'Workout Session', date: '2024-02-01', status: 'ENDED' },
    { id: 8, name: 'Study With Me', date: '2024-02-03', status: 'UPCOMING' }
])

const openModal = ref(false)

function handleCreate(payload: { name: string; date: string; file: File | null }) {
    const thumb = payload.file ? URL.createObjectURL(payload.file) : undefined
    streams.value.unshift({
        id: Date.now(),
        name: payload.name,
        date: payload.date,
        thumbnail: thumb,
        status: 'UPCOMING'
    })
}
</script>

<style scoped></style>