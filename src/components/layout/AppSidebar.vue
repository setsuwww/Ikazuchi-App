<script setup>
import {
    LayoutDashboard,
    ScanSearch,
    History,
    Settings2,
    ChevronLeft,
    ChevronRight,
    Minimize2Icon,
    Blocks,
} from "lucide-vue-next";

import { RouterLink } from "vue-router";

defineProps({
    collapsed: {
        type: Boolean,
        default: false,
    },
});

const emit = defineEmits(["toggle"]);

const navigation = [
    {
        label: "WORKSPACE",
        items: [
            {
                id: "overview",
                label: "Overview",
                icon: LayoutDashboard,
                to: "/overview",
            },
            {
                id: "optimizer",
                label: "Minify & Optimizer",
                icon: ScanSearch,
                to: "/optimizer",
            },
            {
                id: "simplify",
                label: "Simplify",
                icon: Minimize2Icon,
                to: "/simplify",
            },
            {
                id: "components",
                label: "Components",
                icon: Blocks,
                to: "/components",
            },
        ],
    },
    {
        label: "ACTIVITY",
        items: [
            { id: "history", label: "History", icon: History, to: "/history" },
            {
                id: "settings",
                label: "Settings",
                icon: Settings2,
                to: "/settings",
            },
        ],
    },
];
</script>

<template>
    <aside
        :class="[
            'relative flex h-screen shrink-0 flex-col border-r border-zinc-200 bg-white transition-[width] duration-200 ease-in-out',
            collapsed ? 'w-[72px]' : 'w-[248px]',
        ]"
    >
        <!-- Brand -->
        <div
            :class="[
                'relative flex h-16 shrink-0 items-center border-b border-zinc-200',
                collapsed ? 'justify-center px-2' : 'gap-3 px-5',
            ]"
        >
            <img
                src="/icon.png"
                alt="Ikazuchi logo"
                class="size-9 shrink-0 object-contain"
            />

            <div v-if="!collapsed" class="flex min-w-0 flex-col leading-none">
                <span
                    class="bg-linear-to-r from-violet-600 via-violet-400 to-violet-600 bg-clip-text text-[15px] font-semibold tracking-tight text-transparent"
                >
                    Ikazuchi.
                </span>
                <span
                    class="mt-1 text-[10px] font-medium tracking-wide text-zinc-400"
                >
                    DESKTOP STUDIO
                </span>
            </div>

            <button
                type="button"
                @click="emit('toggle')"
                :class="[
                    'flex size-7 shrink-0 items-center justify-center rounded-lg text-zinc-400 transition-colors hover:bg-zinc-100 hover:text-zinc-700',
                    collapsed
                        ? 'absolute left-14 z-10 border border-zinc-200 bg-white shadow-sm'
                        : 'ml-auto',
                ]"
                :aria-label="collapsed ? 'Expand sidebar' : 'Collapse sidebar'"
                :title="collapsed ? 'Expand sidebar' : 'Collapse sidebar'"
            >
                <component
                    :is="collapsed ? ChevronRight : ChevronLeft"
                    :size="16"
                />
            </button>
        </div>

        <!-- Navigation -->
        <nav class="flex-1 space-y-5 overflow-y-auto px-3 py-5">
            <section
                v-for="group in navigation"
                :key="group.label"
                class="space-y-2"
            >
                <h2
                    v-if="!collapsed"
                    class="px-3 text-[10px] font-semibold tracking-[0.13em] text-zinc-400"
                >
                    {{ group.label }}
                </h2>

                <div class="space-y-1">
                    <RouterLink
                        v-for="item in group.items"
                        :key="item.id"
                        :to="item.to"
                        :aria-label="item.label"
                        :title="collapsed ? item.label : undefined"
                        :class="[
                            'group flex h-10 items-center gap-3 rounded-lg text-[13px] transition-colors duration-150',
                            collapsed ? 'justify-center px-0' : 'px-3',
                            $route.path === item.to
                                ? 'bg-violet-50/70 font-semibold text-violet-700'
                                : 'font-medium text-zinc-500 hover:bg-zinc-100/70 hover:text-zinc-900',
                        ]"
                    >
                        <div
                            :class="[
                                'flex size-7 shrink-0 items-center justify-center rounded-lg transition-all duration-150',
                                $route.path === item.to
                                    ? 'border border-violet-200 bg-white text-violet-600 shadow-xs'
                                    : 'text-zinc-400 group-hover:text-zinc-700',
                            ]"
                        >
                            <component
                                :is="item.icon"
                                :size="17"
                                :stroke-width="
                                    $route.path === item.to ? 2.2 : 1.8
                                "
                            />
                        </div>

                        <span v-if="!collapsed" class="truncate">
                            {{ item.label }}
                        </span>

                        <span
                            v-if="$route.path === item.to && !collapsed"
                            class="ml-auto size-1.5 rotate-45 bg-violet-600"
                        />
                    </RouterLink>
                </div>
            </section>
        </nav>

        <!-- Bottom Brand -->
        <div class="border-t border-zinc-100 p-3">
            <div
                :class="[
                    'flex items-center rounded-lg border border-zinc-200/70 bg-zinc-50',
                    collapsed ? 'justify-center p-2' : 'gap-3 p-3',
                ]"
                :title="
                    collapsed ? 'Ikazuchi Desktop · Version 1.0.0' : undefined
                "
            >
                <div class="shrink-0 rounded-lg bg-violet-950 p-0.5">
                    <img
                        src="/icon.png"
                        alt="Ikazuchi"
                        class="size-8 shrink-0 object-contain"
                    />
                </div>

                <div v-if="!collapsed" class="min-w-0 flex-1">
                    <p class="truncate text-xs font-semibold text-zinc-700">
                        Ikazuchi Desktop
                    </p>
                    <p class="mt-0.5 text-[10px] text-zinc-400">
                        Version 1.0.0
                    </p>
                </div>
            </div>
        </div>
    </aside>
</template>
