<script setup lang="ts">
const phases = [
  {
    number: "01",
    title: "Rust foundations",
    weeks: "Weeks 1–3",
    description: "Own values, reason about errors and audit your first platform models.",
    href: "./book/02-rust-core",
  },
  {
    number: "02",
    title: "Secure Rust",
    weeks: "Weeks 4–8",
    description: "Review lifetimes, macros, serialization, unsafe boundaries and concurrency.",
    href: "./book/03-advanced-rust-security",
  },
  {
    number: "03",
    title: "Web3 execution",
    weeks: "Weeks 9–14",
    description: "Build trust models for Solana, NEAR, Soroban, FRAME, CosmWasm and more.",
    href: "./book/05-platform-playbooks",
  },
  {
    number: "04",
    title: "Professional audits",
    weeks: "Weeks 15–20",
    description: "Move from intake to reproducible findings, severity and fix verification.",
    href: "./book/04-audit-method",
  },
  {
    number: "05",
    title: "Capstones",
    weeks: "Weeks 21–24",
    description: "Complete four independent reviews and defend a portfolio of evidence.",
    href: "./book/08-capstones-and-readiness",
  },
];
</script>

<template>
  <section class="course-overview" aria-labelledby="course-path-heading">
    <div class="section-kicker">YOUR PATH</div>
    <div class="section-heading-row">
      <div>
        <h2 id="course-path-heading">From compiler reasoning to audit evidence</h2>
        <p>Every phase ends with a gate. Move forward when the evidence passes—not when the reading ends.</p>
      </div>
      <a class="text-link" href="./book/00-course-map">View complete course map →</a>
    </div>

    <div class="phase-grid">
      <a v-for="phase in phases" :key="phase.number" class="phase-card" :href="phase.href">
        <div class="phase-topline">
          <span class="phase-number">{{ phase.number }}</span>
          <span class="phase-weeks">{{ phase.weeks }}</span>
        </div>
        <h3>{{ phase.title }}</h3>
        <p>{{ phase.description }}</p>
        <span class="phase-arrow" aria-hidden="true">↗</span>
      </a>
    </div>
  </section>

  <section class="method-strip" aria-label="Course learning method">
    <div><span>01</span><strong>Learn</strong><small>Build the model</small></div>
    <div><span>02</span><strong>Predict</strong><small>Commit before running</small></div>
    <div><span>03</span><strong>Break</strong><small>Prove the failure</small></div>
    <div><span>04</span><strong>Report</strong><small>Make it reproducible</small></div>
  </section>

  <section class="home-cta">
    <div>
      <div class="section-kicker">READY WHEN YOU ARE</div>
      <h2>Start with an honest baseline.</h2>
      <p>Take the diagnostic without notes, select your track and let the weekly gates set your pace.</p>
    </div>
    <div class="cta-actions">
      <a class="cta-primary" href="./book/01-setup-and-study-system#4-diagnostic">Take the diagnostic</a>
      <a class="cta-secondary" href="./dashboard">Open dashboard</a>
    </div>
  </section>
</template>
