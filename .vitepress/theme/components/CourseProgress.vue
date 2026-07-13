<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { withBase } from "vitepress";

type Week = {
  number: number;
  title: string;
  phase: string;
  link: string;
};

const weeks: Week[] = [
  { number: 0, title: "Setup and diagnostic", phase: "Orientation", link: "/book/01-setup-and-study-system" },
  { number: 1, title: "Types, ownership and borrowing", phase: "Rust foundations", link: "/book/02-rust-core" },
  { number: 2, title: "Structs, traits, generics and NEAR", phase: "Rust foundations", link: "/book/02-rust-core" },
  { number: 3, title: "Enums, errors and platform models", phase: "Rust foundations", link: "/book/02-rust-core" },
  { number: 4, title: "Collections and complexity", phase: "Secure Rust", link: "/book/03-advanced-rust-security" },
  { number: 5, title: "Lifetimes and interior mutability", phase: "Secure Rust", link: "/book/03-advanced-rust-security" },
  { number: 6, title: "Macros and serialization", phase: "Secure Rust", link: "/book/03-advanced-rust-security" },
  { number: 7, title: "Unsafe Rust and FFI", phase: "Secure Rust", link: "/book/03-advanced-rust-security" },
  { number: 8, title: "Async, concurrency and supply chain", phase: "Secure Rust", link: "/book/03-advanced-rust-security" },
  { number: 9, title: "Blockchain security model", phase: "Web3 execution", link: "/book/04-audit-method" },
  { number: 10, title: "Solana deep dive", phase: "Web3 execution", link: "/book/05-platform-playbooks" },
  { number: 11, title: "NEAR deep dive", phase: "Web3 execution", link: "/book/05-platform-playbooks" },
  { number: 12, title: "Soroban deep dive", phase: "Web3 execution", link: "/book/05-platform-playbooks" },
  { number: 13, title: "FRAME and CosmWasm", phase: "Web3 execution", link: "/book/05-platform-playbooks" },
  { number: 14, title: "Stylus, MultiversX, Cairo and Halo2", phase: "Web3 execution", link: "/book/05-platform-playbooks" },
  { number: 15, title: "Audit intake and architecture", phase: "Professional auditing", link: "/book/04-audit-method" },
  { number: 16, title: "Manual and invariant-led review", phase: "Professional auditing", link: "/book/04-audit-method" },
  { number: 17, title: "DeFi arithmetic and economics", phase: "Professional auditing", link: "/book/06-vulnerability-field-guide" },
  { number: 18, title: "Adversarial testing", phase: "Professional auditing", link: "/book/07-testing-and-tooling" },
  { number: 19, title: "Exploitability and severity", phase: "Professional auditing", link: "/book/04-audit-method" },
  { number: 20, title: "Reporting and fix verification", phase: "Professional auditing", link: "/book/04-audit-method" },
  { number: 21, title: "Solana capstone", phase: "Capstones", link: "/book/08-capstones-and-readiness" },
  { number: 22, title: "NEAR or Soroban capstone", phase: "Capstones", link: "/book/08-capstones-and-readiness" },
  { number: 23, title: "FRAME, CosmWasm or Stylus capstone", phase: "Capstones", link: "/book/08-capstones-and-readiness" },
  { number: 24, title: "Unseen audit and portfolio defense", phase: "Capstones", link: "/book/08-capstones-and-readiness" },
];

const storageKey = "rust-web3-course-progress-v1";
const completed = ref<number[]>([]);
const track = ref("standard");
const hydrated = ref(false);

onMounted(() => {
  const saved = localStorage.getItem(storageKey);
  if (saved) {
    try {
      const parsed = JSON.parse(saved);
      completed.value = Array.isArray(parsed.completed) ? parsed.completed : [];
      track.value = typeof parsed.track === "string" ? parsed.track : "standard";
    } catch {
      localStorage.removeItem(storageKey);
    }
  }
  hydrated.value = true;
});

watch([completed, track], () => {
  if (hydrated.value) {
    localStorage.setItem(storageKey, JSON.stringify({ completed: completed.value, track: track.value }));
  }
}, { deep: true });

const completedSet = computed(() => new Set(completed.value));
const percent = computed(() => Math.round((completed.value.length / weeks.length) * 100));
const nextWeek = computed(() => weeks.find((week) => !completedSet.value.has(week.number)) ?? weeks.at(-1)!);
const phases = computed(() => [...new Set(weeks.map((week) => week.phase))]);

function toggleWeek(number: number) {
  completed.value = completedSet.value.has(number)
    ? completed.value.filter((week) => week !== number)
    : [...completed.value, number].sort((a, b) => a - b);
}

function resetProgress() {
  if (window.confirm("Reset all locally saved course progress?")) {
    completed.value = [];
    track.value = "standard";
  }
}
</script>

<template>
  <div class="progress-dashboard">
    <section class="progress-hero">
      <div class="progress-ring" :style="{ '--progress': `${percent * 3.6}deg` }">
        <div><strong>{{ percent }}%</strong><span>complete</span></div>
      </div>
      <div class="progress-summary">
        <span class="dashboard-label">YOUR COURSE</span>
        <h2>{{ completed.length }} of {{ weeks.length }} weekly gates complete</h2>
        <p>Progress is stored in this browser. Check a week only after its gate passes.</p>
        <div class="track-control">
          <label for="course-track">Study track</label>
          <select id="course-track" v-model="track">
            <option value="foundation">Foundation · 24–32 weeks</option>
            <option value="standard">Standard · 24 weeks</option>
            <option value="experienced">Experienced · 16–24 weeks</option>
            <option value="accelerated">Accelerated · 12–18 weeks</option>
          </select>
        </div>
      </div>
      <a class="continue-card" :href="withBase(nextWeek.link)">
        <span>CONTINUE</span>
        <strong>Week {{ nextWeek.number }}</strong>
        <small>{{ nextWeek.title }}</small>
        <b aria-hidden="true">→</b>
      </a>
    </section>

    <section v-for="phase in phases" :key="phase" class="phase-checklist">
      <div class="checklist-heading">
        <h3>{{ phase }}</h3>
        <span>{{ weeks.filter((week) => week.phase === phase && completedSet.has(week.number)).length }}/{{ weeks.filter((week) => week.phase === phase).length }}</span>
      </div>
      <div class="week-list">
        <div v-for="week in weeks.filter((item) => item.phase === phase)" :key="week.number" class="week-row">
          <input
            :id="`week-${week.number}`"
            type="checkbox"
            :checked="completedSet.has(week.number)"
            @change="toggleWeek(week.number)"
          />
          <label class="custom-check" :for="`week-${week.number}`" :aria-label="`Mark Week ${week.number} complete`">✓</label>
          <span class="week-number">W{{ String(week.number).padStart(2, "0") }}</span>
          <label class="week-title" :for="`week-${week.number}`">{{ week.title }}</label>
          <a :href="withBase(week.link)" :aria-label="`Open Week ${week.number}: ${week.title}`">Open →</a>
        </div>
      </div>
    </section>

    <button class="reset-button" type="button" @click="resetProgress">Reset local progress</button>
  </div>
</template>
