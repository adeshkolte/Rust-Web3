<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { withBase } from "vitepress";

type Exercise = {
  id: string;
  family: string;
  level: number;
  platform: string;
  prompt: string;
  hint: string;
  expected: string;
  explanation: string;
  proofOrTest: string;
  commonTrap: string;
};

type Family = {
  family: string;
  file: string;
  count: number;
  levels: number[];
  platforms: string[];
};

const progressKey = "rust-web3-exercise-progress-v1";
const exercises = ref<Exercise[]>([]);
const families = ref<Family[]>([]);
const loading = ref(true);
const loadError = ref("");
const family = ref("");
const level = ref("all");
const platform = ref("all");
const currentIndex = ref(0);
const hintVisible = ref(false);
const answerVisible = ref(false);
const completed = ref<string[]>([]);

onMounted(async () => {
  const saved = localStorage.getItem(progressKey);
  if (saved) {
    try {
      const parsed = JSON.parse(saved);
      completed.value = Array.isArray(parsed) ? parsed : [];
    } catch {
      localStorage.removeItem(progressKey);
    }
  }

  try {
    const response = await fetch(withBase("/data/exercises/manifest.json"));
    if (!response.ok) throw new Error(`Exercise manifest returned ${response.status}`);
    const manifest = await response.json();
    families.value = manifest.families;
    family.value = families.value[0]?.family ?? "";
    await loadFamily(family.value);
  } catch (error) {
    loadError.value = error instanceof Error ? error.message : "Could not load the exercise bank.";
  } finally {
    loading.value = false;
  }
});

watch(completed, () => {
  localStorage.setItem(progressKey, JSON.stringify(completed.value));
}, { deep: true });

const platforms = computed(() => [...new Set(exercises.value.map((exercise) => exercise.platform))].sort());
const filtered = computed(() => exercises.value.filter((exercise) =>
  (level.value === "all" || exercise.level === Number(level.value))
  && (platform.value === "all" || exercise.platform === platform.value)
));
const current = computed(() => filtered.value[currentIndex.value]);
const isComplete = computed(() => current.value ? completed.value.includes(current.value.id) : false);

watch([level, platform], () => {
  currentIndex.value = 0;
  hintVisible.value = false;
  answerVisible.value = false;
});

watch(family, async (nextFamily, previousFamily) => {
  if (nextFamily && previousFamily && nextFamily !== previousFamily) {
    await loadFamily(nextFamily);
  }
});

async function loadFamily(name: string) {
  const selected = families.value.find((item) => item.family === name);
  if (!selected) return;
  loading.value = true;
  loadError.value = "";
  try {
    const response = await fetch(withBase(`/data/exercises/${selected.file}`));
    if (!response.ok) throw new Error(`Exercise family returned ${response.status}`);
    exercises.value = await response.json();
    level.value = "all";
    platform.value = "all";
    chooseRandom();
  } catch (error) {
    loadError.value = error instanceof Error ? error.message : "Could not load this exercise family.";
  } finally {
    loading.value = false;
  }
}

function chooseRandom() {
  if (!filtered.value.length) return;
  currentIndex.value = Math.floor(Math.random() * filtered.value.length);
  hintVisible.value = false;
  answerVisible.value = false;
}

function nextExercise() {
  if (!filtered.value.length) return;
  currentIndex.value = (currentIndex.value + 1) % filtered.value.length;
  hintVisible.value = false;
  answerVisible.value = false;
}

async function surpriseMe() {
  if (!families.value.length) return;
  const selected = families.value[Math.floor(Math.random() * families.value.length)];
  if (selected.family === family.value) chooseRandom();
  else family.value = selected.family;
}

function revealAnswer() {
  if (answerVisible.value || window.confirm("Have you made a complete attempt before checking the answer?")) {
    answerVisible.value = !answerVisible.value;
  }
}

function toggleComplete() {
  if (!current.value) return;
  completed.value = isComplete.value
    ? completed.value.filter((id) => id !== current.value!.id)
    : [...completed.value, current.value.id];
}
</script>

<template>
  <div class="exercise-browser">
    <div v-if="loading" class="exercise-state">Loading 12,288 exercises…</div>
    <div v-else-if="loadError" class="exercise-state exercise-error">{{ loadError }}</div>
    <template v-else>
      <section class="exercise-toolbar" aria-label="Exercise filters">
        <label>
          <span>Family</span>
          <select v-model="family">
            <option v-for="item in families" :key="item.family" :value="item.family">{{ item.family }}</option>
          </select>
        </label>
        <label>
          <span>Level</span>
          <select v-model="level">
            <option value="all">All levels</option>
            <option v-for="item in ['1', '2', '3', '4', '5']" :key="item" :value="item">Level {{ item }}</option>
          </select>
        </label>
        <label>
          <span>Platform</span>
          <select v-model="platform">
            <option value="all">All platforms</option>
            <option v-for="item in platforms" :key="item" :value="item">{{ item }}</option>
          </select>
        </label>
        <button type="button" @click="surpriseMe">Surprise me</button>
      </section>

      <div class="exercise-meta-row">
        <span>{{ filtered.length.toLocaleString() }} matching in this family</span>
        <span>{{ completed.length.toLocaleString() }} marked complete in this browser</span>
      </div>

      <article v-if="current" class="exercise-card">
        <header>
          <div>
            <span class="exercise-id">{{ current.id }}</span>
            <h2>{{ current.family.replaceAll("-", " ") }}</h2>
          </div>
          <div class="exercise-badges">
            <span>Level {{ current.level }}</span>
            <span>{{ current.platform }}</span>
          </div>
        </header>
        <p class="exercise-prompt">{{ current.prompt }}</p>
        <div v-if="hintVisible" class="hint-box">
          <strong>Hint</strong>
          <p>{{ current.hint }}</p>
        </div>
        <div v-if="answerVisible" class="answer-box">
          <div>
            <strong>Expected analysis</strong>
            <p>{{ current.expected }}</p>
          </div>
          <div>
            <strong>Why</strong>
            <p>{{ current.explanation }}</p>
          </div>
          <div>
            <strong>Proof or test</strong>
            <p>{{ current.proofOrTest }}</p>
          </div>
          <div>
            <strong>Common trap</strong>
            <p>{{ current.commonTrap }}</p>
          </div>
        </div>
        <footer>
          <button class="secondary-action" type="button" @click="hintVisible = !hintVisible">
            {{ hintVisible ? "Hide hint" : "Reveal hint" }}
          </button>
          <button class="secondary-action" :class="{ completed: isComplete }" type="button" @click="toggleComplete">
            {{ isComplete ? "✓ Completed" : "Mark complete" }}
          </button>
          <button class="secondary-action" type="button" @click="revealAnswer">
            {{ answerVisible ? "Hide answer" : "Check answer" }}
          </button>
          <button class="primary-action" type="button" @click="nextExercise">Next exercise →</button>
        </footer>
      </article>

      <div v-else class="exercise-state">No exercises match these filters.</div>
    </template>
  </div>
</template>
