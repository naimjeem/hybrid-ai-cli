import { Ollama } from 'ollama';
import { OLLAMA_HOST } from './config.js';

const ollama = new Ollama({ host: OLLAMA_HOST });

export async function runLocalModel(prompt: string, model: string = 'llama3.2'): Promise<string> {
  const response = await ollama.chat({
    model,
    messages: [{ role: 'user', content: prompt }],
  });

  return response.message.content;
}
