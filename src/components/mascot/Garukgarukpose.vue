<script setup>
defineProps({
  label: {
    type: String,
    default: "Ikazuchi mascot scratching behind its ear",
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
    <ellipse
      cx="70"
      cy="126"
      rx="32"
      ry="5.5"
      fill="rgba(147, 51, 234, 0.16)"
    />

    <!-- Tail -->
    <g class="scratch-tail">
      <path
        d="M90 112 C108 112, 118 96, 111 85 C106 78, 97 83, 100 92 C102 99, 95 105, 88 106"
        fill="#c084fc"
        stroke="#18181b"
        stroke-width="3.6"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    </g>

    <!-- Body -->
    <g class="scratch-body">
      <path
        d="M46 84 C44 97, 44 113, 52 118 L88 118 C96 113, 96 97, 94 84 Z"
        fill="#ffffff"
        stroke="#18181b"
        stroke-width="3.6"
        stroke-linejoin="round"
      />
      <!-- Chest lightning bolt -->
      <path
        d="M68 92 L74 92 L70 98 L75 98 L66 107 L69 100 L65 100 Z"
        fill="#9333ea"
      />
    </g>

    <!-- Supporting Left Hind Leg + Front Paws -->
    <g class="scratch-hind-left">
      <ellipse
        cx="46"
        cy="115"
        rx="8"
        ry="6"
        fill="#ffffff"
        stroke="#18181b"
        stroke-width="3.6"
      />
    </g>

    <g class="scratch-front-paws">
      <rect
        x="52"
        y="108"
        width="12"
        height="13"
        rx="6"
        fill="#ffffff"
        stroke="#18181b"
        stroke-width="3.6"
      />
      <rect
        x="75"
        y="108"
        width="12"
        height="13"
        rx="6"
        fill="#ffffff"
        stroke="#18181b"
        stroke-width="3.6"
      />
    </g>

    <!-- Head Assembly (tilts slightly toward the scratching right leg) -->
    <g class="scratch-head">
      <!-- Lightning crest -->
      <path
        d="M65 9 L75 9 L70 19 L77 19 L63 32 L67 21 L61 21 Z"
        fill="#9333ea"
        stroke="#18181b"
        stroke-width="3.2"
        stroke-linejoin="round"
      />

      <!-- Left ear -->
      <g class="scratch-ear-left">
        <path
          d="M34 46 L30 22 L53 35 Z"
          fill="#ffffff"
          stroke="#18181b"
          stroke-width="3.6"
          stroke-linejoin="round"
        />
        <polygon points="36,41 34,28 47,36" fill="#a855f7" />
      </g>

      <!-- Right ear (twitching while scratched) -->
      <g class="scratch-ear-right">
        <path
          d="M106 46 L110 22 L87 35 Z"
          fill="#ffffff"
          stroke="#18181b"
          stroke-width="3.6"
          stroke-linejoin="round"
        />
        <polygon points="104,41 106,28 93,36" fill="#a855f7" />
      </g>

      <!-- Rounded head -->
      <path
        d="M32 58 C25 56, 25 49, 32 45 C34 37, 45 33, 70 33 C95 33, 106 37, 108 45 C115 49, 115 56, 108 58 C110 75, 98 86, 70 86 C42 86, 30 75, 32 58 Z"
        fill="#ffffff"
        stroke="#18181b"
        stroke-width="3.6"
        stroke-linejoin="round"
      />

      <!-- Face screen -->
      <rect x="40" y="43" width="60" height="35" rx="16" fill="#110f1a" />

      <!-- Left eye: Purple '>' -->
      <g class="scratch-eye-left">
        <path
          d="M50 55 L59 60.5 L50 66"
          fill="none"
          stroke="#a855f7"
          stroke-width="3.4"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </g>

      <!-- Right eye: Purple '_' -->
      <g class="scratch-eye-right">
        <line
          x1="78"
          y1="64"
          x2="90"
          y2="64"
          stroke="#a855f7"
          stroke-width="3.4"
          stroke-linecap="round"
        />
      </g>
    </g>

    <!-- Raised Right Hind Leg scratching behind right ear -->
    <g class="scratch-hind-right">
      <path
        d="M91 112 C110 103, 118 72, 109 44"
        fill="none"
        stroke="#18181b"
        stroke-width="11"
        stroke-linecap="round"
      />
      <path
        d="M91 112 C110 103, 118 72, 109 44"
        fill="none"
        stroke="#ffffff"
        stroke-width="4.2"
        stroke-linecap="round"
      />
      <ellipse
        cx="109"
        cy="42"
        rx="6"
        ry="5.5"
        fill="#ffffff"
        stroke="#18181b"
        stroke-width="3.4"
      />
    </g>
  </svg>
</template>

<style scoped>
.scratch-head {
  transform-origin: 70px 84px;
  animation: scratch-head-tilt 3.2s ease-in-out infinite;
}

.scratch-ear-right {
  transform-origin: 96px 40px;
  animation: scratch-ear-twitch 3.2s ease-in-out infinite;
}

.scratch-hind-right {
  transform-origin: 91px 112px;
  animation: scratch-leg-motion 3.2s ease-in-out infinite;
}

.scratch-tail {
  transform-origin: 89px 110px;
  animation: scratch-tail-sway 2.8s ease-in-out infinite;
}

@keyframes scratch-leg-motion {
  0%,
  100% {
    transform: rotate(36deg);
  }
  18% {
    transform: rotate(0deg);
  }
  28% {
    transform: rotate(-6deg) translateY(-2px);
  }
  38% {
    transform: rotate(4deg);
  }
  48% {
    transform: rotate(-6deg) translateY(-2px);
  }
  58% {
    transform: rotate(4deg);
  }
  68% {
    transform: rotate(-5deg) translateY(-1px);
  }
  84% {
    transform: rotate(36deg);
  }
}

@keyframes scratch-head-tilt {
  0%,
  100% {
    transform: rotate(0deg);
  }
  20%,
  72% {
    transform: rotate(5deg);
  }
  86% {
    transform: rotate(0deg);
  }
}

@keyframes scratch-ear-twitch {
  0%,
  20%,
  74%,
  100% {
    transform: rotate(0deg);
  }
  30%,
  50%,
  68% {
    transform: rotate(7deg);
  }
  40%,
  60% {
    transform: rotate(-3deg);
  }
}

@keyframes scratch-tail-sway {
  0%,
  100% {
    transform: rotate(0deg);
  }
  50% {
    transform: rotate(9deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .scratch-head,
  .scratch-ear-right,
  .scratch-hind-right,
  .scratch-tail {
    animation: none;
  }
  .scratch-hind-right {
    transform: rotate(0deg);
  }
}
</style>
