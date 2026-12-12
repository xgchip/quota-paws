<script setup>
defineProps({blue:Boolean,sleepy:Boolean})
</script>
<template>
  <svg class="kitten" :class="{blue,sleepy}" viewBox="0 0 160 94" fill="none" aria-hidden="true">
    <g stroke="#3b2931" stroke-width="2.6" stroke-linejoin="round" stroke-linecap="round">
      <g class="tail">
        <path d="M109 68 Q145 71 141 43 C139 34 149 31 152 41 Q161 80 118 83" stroke-width="3" fill="var(--coat)"/>
        <path d="M143 46 Q148 43 151 44 M143 55 L151 56" stroke-width="4" stroke="var(--stripe)"/>
      </g>
      <g class="head">
        <path d="M31 45 Q28 21 34 7 Q39 -1 60 17 Q80 11 100 17 Q121 -1 126 7 Q132 21 129 45 C146 96 14 96 31 45Z" fill="var(--coat)"/>
        <path d="M38 29 Q37 18 39 12 Q43 12 53 21 Q44 23 38 29 M122 29 Q123 18 121 12 Q117 12 107 21 Q116 23 122 29" fill="#ff948a" stroke="none"/>
        <path d="M31 47 Q35 63 53 59 Q69 54 74 39 Q80 25 86 39 Q91 54 107 59 Q125 63 129 47 C139 90 21 90 31 47Z" stroke="none" fill="var(--cream)"/>
        <path d="M68 19 L70 25 M80 18 V27 M92 19 L90 25 M33 38 L40 41 M127 38 L120 41" stroke-width="4.8" stroke="var(--stripe)"/>
        <g class="eyes" fill="#322333" stroke="none">
          <ellipse cx="58" cy="46" rx="6.1" ry="7.5"/><ellipse cx="102" cy="46" rx="6.1" ry="7.5"/>
          <g fill="white"><circle cx="56.5" cy="43.5" r="2.3"/><circle cx="100.5" cy="43.5" r="2.3"/></g>
        </g>
        <path class="lids" d="M52 47q6 7 12 0 M96 47q6 7 12 0"/>
        <path d="M76 49 Q80 47 84 49 Q80 56 76 49" fill="#844445" stroke="none"/>
        <path d="M73 54q3 5 7 -1q4 6 7 1" stroke-width="2"/>
        <path d="M44 50l-17 -3M44 55l-16 3M116 50l17 -3M116 55l16 3" stroke-width="1.8"/>
        <g stroke="none" fill="#f98983" opacity=".78"><ellipse cx="50" cy="55" rx="6" ry="3"/><ellipse cx="110" cy="55" rx="6" ry="3"/></g>
      </g>
      <path d="M44 68 Q61 80 116 68" stroke="#392930" stroke-width="8"/>
      <path d="M44 68 Q61 80 116 68" stroke="var(--collar)" stroke-width="5"/>
      <circle cx="80" cy="76" r="6" fill="#ffda78" stroke-width="1.8"/>
      <path d="M79 77h2v3" stroke-width="1.6"/>
      <g stroke-width="2.3" fill="var(--cream)">
        <path d="M30 77 C30 63 54 63 54 77 C54 90 30 90 30 77Z M106 77 C106 63 130 63 130 77 C130 90 106 90 106 77Z"/>
        <path d="M38 85v-5 M46 85v-5 M114 85v-5 M122 85v-5" stroke="#ccac98" stroke-width="1.6"/>
      </g>
    </g>
  </svg>
</template>
<style scoped>
.kitten{--coat:#ffb75e;--cream:#fff4de;--stripe:#df763a;--collar:#59c8b8;width:156px;position:absolute;left:4px;top:1px;z-index:1;pointer-events:none;overflow:visible;filter:drop-shadow(0 1px 1px #29152342)}
.blue{--coat:#a3b8d4;--cream:#f2f6ff;--stripe:#637da4;--collar:#fc8396}
.head{transform-origin:80px 70px;animation:breathe 4s ease-in-out infinite}
.eyes{transform-origin:80px 46px;animation:blink 6s infinite}
.tail{transform-origin:115px 74px;animation:wag 3s ease-in-out infinite}
.blue g{animation-delay:-1.6s}
.lids,.sleepy .eyes{display:none}
.sleepy .lids{display:block}
.sleepy .head{animation-duration:6s}
.sleepy .tail{animation-duration:8s}
@keyframes breathe{50%{transform:translateY(2px) rotate(-1.7deg)}}
@keyframes blink{0%,42%,46%,100%{transform:scaleY(1)}44%{transform:scaleY(.07)}}
@keyframes wag{50%{transform:rotate(-13deg)}}
@media(prefers-reduced-motion:reduce){.kitten g{animation:none}}
</style>
