<script setup>
defineProps({
  label: {
    type: String,
    default: "Ikazuchi mascot sleeping peacefully",
  },
});
</script>

<template>
  <svg
    viewBox="0 0 140 140"
    class="mascot-svg h-full w-full overflow-visible"
    role="img"
    :aria-label="label"
  >
    <!-- Ground shadow -->
    <ellipse cx="70" cy="122" rx="40" ry="6" fill="rgba(147, 51, 234, 0.14)"/>

    <!-- Curled Body Group -->
    <g class="sleep-body">
      <!-- Tail curled beside body -->
      <g class="sleep-tail">
        <path d="M94 114 C112 114, 118 102, 108 96 C100 92, 95 99, 100 105" fill="#c084fc" stroke="#18181b" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/>
      </g>

      <!-- Curled torso -->
      <path d="M36 96 C34 86, 46 82, 70 82 C94 82, 106 88, 104 102 C102 114, 90 118, 70 118 C48 118, 38 112, 36 96 Z" fill="#ffffff" stroke="#18181b" stroke-width="3.6" stroke-linejoin="round"/>

      <!-- Relaxed hind legs tucked in -->
      <g class="sleep-hind-legs">
        <ellipse cx="42" cy="112" rx="9" ry="5.5" fill="#ffffff" stroke="#18181b" stroke-width="3.6"/>
        <ellipse cx="97" cy="112" rx="8" ry="5.5" fill="#ffffff" stroke="#18181b" stroke-width="3.6"/>
      </g>

      <!-- Relaxed front paws resting forward -->
      <g class="sleep-front-paws">
        <ellipse cx="58" cy="114" rx="7.5" ry="5" fill="#ffffff" stroke="#18181b" stroke-width="3.6"/>
        <ellipse cx="82" cy="114" rx="7.5" ry="5" fill="#ffffff" stroke="#18181b" stroke-width="3.6"/>
      </g>
    </g>

    <!-- Lowered Head Assembly -->
    <g class="sleep-head">
      <!-- Lightning crest -->
      <path d="M65 22 L75 22 L70 31 L77 31 L63 43 L67 33 L61 33 Z" fill="#9333ea" stroke="#18181b" stroke-width="3.2" stroke-linejoin="round"/>

      <!-- Relaxed Left Ear -->
      <g class="sleep-ear-left">
        <path d="M34 57 L28 36 L52 47 Z" fill="#ffffff" stroke="#18181b" stroke-width="3.6" stroke-linejoin="round"/>
        <polygon points="35,52 32,41 46,48" fill="#a855f7" />
      </g>

      <!-- Relaxed Right Ear -->
      <g class="sleep-ear-right">
        <path d="M106 57 L112 36 L88 47 Z" fill="#ffffff" stroke="#18181b" stroke-width="3.6" stroke-linejoin="round"/>
        <polygon points="105,52 108,41 94,48" fill="#a855f7" />
      </g>

      <!-- Rounded head -->
      <path
        d="M32 70 C25 68, 25 61, 32 57 C34 49, 45 45, 70 45 C95 45, 106 49, 108 57 C115 61, 115 68, 108 70 C110 87, 98 98, 70 98 C42 98, 30 87, 32 70 Z" fill="#ffffff" stroke="#18181b" stroke-width="3.6" stroke-linejoin="round"
      />

      <!-- Face screen -->
      <rect x="40" y="55" width="60" height="35" rx="16" fill="#110f1a" />

      <!-- Left eye: Gentle curved sleeping line -->
      <g class="sleep-eye-left">
        <path d="M48 72 Q55 77 62 72" fill="none" stroke="#a855f7" stroke-width="3.2" stroke-linecap="round"/>
      </g>

      <!-- Right eye: Gentle curved sleeping line -->
      <g class="sleep-eye-right">
        <path d="M78 72 Q85 77 92 72" fill="none" stroke="#a855f7" stroke-width="3.2" stroke-linecap="round"/>
      </g>
    </g>

    <!-- Floating purple Zzz -->
    <g aria-hidden="true" font-family="monospace" font-weight="700">
      <text x="104" y="40" font-size="13" fill="#a855f7" class="sleep-z1">Z</text>
      <text x="115" y="28" font-size="10" fill="#c084fc" class="sleep-z2">z</text>
      <text x="123" y="18" font-size="8" fill="#d8b4fe" class="sleep-z3">z</text>
    </g>
  </svg>
</template>

<style scoped>
.sleep-body {
  transform-origin: 70px 116px;
  animation: sleep-breathe 4.2s ease-in-out infinite;
}

.sleep-head {
  transform-origin: 70px 94px;
  animation: sleep-head-nod 4.2s ease-in-out infinite;
}

.sleep-ear-left {
  transform-origin: 42px 52px;
  animation: sleep-ear-twitch 6.5s ease-in-out infinite;
}

.sleep-z1 {
  animation: sleep-zzz 3.2s ease-out infinite;
}

.sleep-z2 {
  animation: sleep-zzz 3.2s ease-out 0.7s infinite;
}

.sleep-z3 {
  animation: sleep-zzz 3.2s ease-out 1.4s infinite;
}

@keyframes sleep-breathe {
  0%,
  100% {
    transform: scale(1, 1);
  }
  50% {
    transform: scale(1.025, 0.975);
  }
}

@keyframes sleep-head-nod {
  0%,
  100% {
    transform: translateY(0px);
  }
  50% {
    transform: translateY(1.5px);
  }
}

@keyframes sleep-ear-twitch {
  0%,
  84%,
  100% {
    transform: rotate(0deg);
  }
  90% {
    transform: rotate(-6deg);
  }
  95% {
    transform: rotate(2deg);
  }
}

@keyframes sleep-zzz {
  0% {
    opacity: 0;
    transform: translate(0px, 6px);
  }
  30% {
    opacity: 0.9;
  }
  100% {
    opacity: 0;
    transform: translate(4px, -14px);
  }
}

@media (prefers-reduced-motion: reduce) {
  .sleep-body,
  .sleep-head,
  .sleep-ear-left,
  .sleep-z1,
  .sleep-z2,
  .sleep-z3 {
    animation: none;
  }
}
</style>
