import { mount } from "nsh";
import { QueryClient, QueryClientProvider } from "nsh-query";
import { TodoList } from "./src/todos";

const client = new QueryClient();

mount(() => (
  <QueryClientProvider client={client}>
    <TodoList />
  </QueryClientProvider>
));
