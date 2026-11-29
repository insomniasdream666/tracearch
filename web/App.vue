<template>
  <div>
    <header class="app-header">
      <div class="logo">
        <svg viewBox="0 0 40 40" width="32" height="32">
          <rect x="4" y="8" width="14" height="24" rx="2" fill="#4f46e5"/>
          <rect x="22" y="8" width="14" height="24" rx="2" fill="#7c3aed"/>
          <circle cx="13" cy="16" r="3" fill="#ffffff"/>
          <circle cx="27" cy="16" r="3" fill="#ffffff"/>
          <rect x="6" y="24" width="12" height="4" rx="1" fill="#ffffff"/>
          <rect x="22" y="24" width="12" height="4" rx="1" fill="#ffffff"/>
        </svg>
        <h1>Tracearch</h1>
      </div>
      <nav class="nav-links">
        <button class="nav-btn active">Boards</button>
        <button class="nav-btn">Design</button>
        <button class="nav-btn">Verify</button>
        <button class="nav-btn">AI Copilot</button>
      </nav>
    </header>
    <main class="main-content">
      <section class="boards-view">
        <h2>Your Boards</h2>
        <div class="board-list">
          <div class="board-card" v-for="board in boards" :key="board.id" @click="loadBoard(board.id)">
            <div class="board-card-header">
              <h3>{{ board.name }}</h3>
              <span class="board-status">{{ board.status }}</span>
            </div>
            <p class="board-desc">{{ board.description }}</p>
            <span class="board-meta">Last edited: {{ board.updatedAt }}</span>
          </div>
        </div>
        <button class="btn-primary" @click="newBoard">New Board</button>
      </section>
    </main>
  </div>
</template>

<script>
import { ref, onMounted } from 'vue';

export default {
  name: 'App',
  setup() {
    const boards = ref([
      { id: 1, name: 'My First Board', description: 'A simple test board', status: 'draft', updatedAt: '2026-11-27' }
    ]);

    const loadBoard = (id) => {
      console.log('Loading board:', id);
    };

    const newBoard = () => {
      const id = Date.now();
      boards.value.push({
        id,
        name: 'Untitled Board',
        description: 'New board',
        status: 'draft',
        updatedAt: new Date().toISOString().split('T')[0]
      });
    };

    onMounted(() => {
      console.log('Tracearch frontend mounted');
    });

    return { boards, loadBoard, newBoard };
  }
};
</script>
