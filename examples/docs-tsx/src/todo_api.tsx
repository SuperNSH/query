export interface Todo {
  id: string;
  title: string;
  done: boolean;
}

export async function fetchTodos(signal: AbortSignal): Promise<Todo[]> {
  const res = await fetch("https://api.example.com/todos", { signal });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json() as Promise<Todo[]>;
}

export async function sendToggle(id: string): Promise<void> {
  const res = await fetch(`https://api.example.com/todos/${id}/toggle`, { method: "POST" });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
}
