import { client, persister } from "./cache";

export async function signOut(): Promise<void> {
  await client.cancelQueries();
  client.clear();
  await persister.removeClient();
}
