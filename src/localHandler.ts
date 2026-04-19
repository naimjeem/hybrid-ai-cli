import { Ollama } from 'ollama';

const ollama = new Ollama({ host: 'http://127.0.0.1:11434' });
type LocalChatClient = Pick<Ollama, 'chat'>;

export async function runLocalModel(
  prompt: string,
  model: string = 'llama3.2',
  client: LocalChatClient = ollama,
): Promise<string> {
  const response = await client.chat({
    model,
    messages: [{ role: 'user', content: prompt }],
  });

  return response.message.content;
}
