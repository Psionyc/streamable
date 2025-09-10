<template>
    <div @click="router.push('/stream')"
        class="rounded-xl overflow-hidden bg-gray-800/80 hover:bg-gray-800 transition-colors duration-200 cursor-pointer">
        <div class="relative aspect-video w-full">
            <img :src="effectiveThumbnail" alt="thumbnail" class="absolute inset-0 w-full h-full object-cover"
                loading="lazy" />
        </div>
        <div class="p-4">
            <h3 class="text-white text-sm font-medium truncate">{{ name }}</h3>
            <p class="text-gray-400 text-xs">{{ formattedDate }} •
                <span :class="statusClass">{{ status }}</span>
            </p>
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'

const router = useRouter();

enum StreamStatus {
    LIVE = 'LIVE',
    ENDED = 'ENDED',
    UPCOMING = 'UPCOMING',
}

interface Props {
    name: string
    date: string
    thumbnail?: string
    status: StreamStatus
}

const { name, date, thumbnail, status } = defineProps<Props>()

const formattedDate = computed(() => {
    const d = new Date(date)
    return isNaN(d.getTime())
        ? date
        : d.toLocaleDateString('en-US', { year: 'numeric', month: 'short', day: 'numeric' })
})

// Deterministic placeholder image when no thumbnail is provided
const effectiveThumbnail = computed(() => {
    if (thumbnail && thumbnail.length) return thumbnail
    const seed = encodeURIComponent(name)
    // 640x360 (16:9)
    return `https://picsum.photos/seed/${seed}/640/360`
})

const statusClass = computed(() => {
    switch (status) {
        case StreamStatus.LIVE: return 'text-green-400'
        case StreamStatus.UPCOMING: return 'text-orange-400'
        case StreamStatus.ENDED: return 'text-red-400'
        default: return 'text-gray-400'
    }
})
</script>

<style scoped>
/* Card-specific tweaks can go here */
</style>