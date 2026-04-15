import { Ollama } from 'ollama';

const ollama = new Ollama({ host: 'http://127.0.0.1:11434' });

export async function runLocalModel(prompt: string, model: string = 'llama3.2'): Promise<string> {
  const response = await ollama.chat({
    model,
    messages: [{ role: 'user', content: prompt }],
  });

  return response.message.content;
}
