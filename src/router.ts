import { Ollama } from 'ollama';
import { OLLAMA_HOST } from './config.js';

const ollama = new Ollama({ host: OLLAMA_HOST });

export type IntendedTarget = 'LOCAL' | 'CLOUD';

/**
 * Determines whether a prompt should be handled locally (simple logic, summarization, basic drafting)
 * or via cloud (complex logic, math, heavy reasoning).
 * 
 * Uses a small local model to make this router decision quickly.
 */
export async function determineIntent(prompt: string, localModel: string = 'llama3.2'): Promise<IntendedTarget> {
  const routerPrompt = `
You are an intelligent Intent Router for an AI system.
Your job is to decide whether the user's prompt should be sent to a lightweight LOCAL model or a large CLOUD model.

Route to CLOUD if the prompt involves:
- Complex mathematical reasoning
- Deep programming or architectural design
- Advanced logical puzzles
- Very nuance-heavy analysis
- Complex system design
- CPU/GPU/TPU/Memory intensive tasks

Route to LOCAL if the prompt involves:
- Simple summarization
- Basic text generation (emails, simple drafts)
- General knowledge questions
- Casual conversation

User Prompt: "${prompt}"

Output exactly one word: "LOCAL" or "CLOUD". Do not output anything else.
`;

  try {
    const response = await ollama.chat({
      model: localModel,
      messages: [{ role: 'user', content: routerPrompt }],
      options: {
        temperature: 0.1,
      }
    });

    const output = response.message.content.trim().toUpperCase();
    if (output.includes('CLOUD')) {
      return 'CLOUD';
    }
    return 'LOCAL';
  } catch (error) {
    // If routing via local model fails, default to cloud to be safe
    console.error('Failed to run local intent router. Defaulting to CLOUD.');
    return 'CLOUD';
  }
}
