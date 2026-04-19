import { Ollama } from 'ollama';

const ollama = new Ollama({ host: 'http://127.0.0.1:11434' });

export type IntendedTarget = 'LOCAL' | 'CLOUD';
type RouterChatClient = Pick<Ollama, 'chat'>;

export function buildRouterPrompt(prompt: string): string {
  return `
You are an intelligent Intent Router for an AI system.
Your job is to decide whether the user's prompt should be sent to a lightweight LOCAL model or a large CLOUD model.

Route to CLOUD if the prompt involves:
- Complex mathematical reasoning
- Deep programming or architectural design
- Advanced logical puzzles
- Very nuance-heavy analysis

Route to LOCAL if the prompt involves:
- Simple summarization
- Basic text generation (emails, simple drafts)
- General knowledge questions
- Casual conversation

User Prompt: "${prompt}"

Output exactly one word: "LOCAL" or "CLOUD". Do not output anything else.
`;
}

export function parseRouterOutput(output: string): IntendedTarget {
  return output.trim().toUpperCase().includes('CLOUD') ? 'CLOUD' : 'LOCAL';
}

/**
 * Determines whether a prompt should be handled locally (simple logic, summarization, basic drafting)
 * or via cloud (complex logic, math, heavy reasoning).
 * 
 * Uses a small local model to make this router decision quickly.
 */
export async function determineIntent(
  prompt: string,
  localModel: string = 'llama3.2',
  client: RouterChatClient = ollama,
): Promise<IntendedTarget> {
  try {
    const response = await client.chat({
      model: localModel,
      messages: [{ role: 'user', content: buildRouterPrompt(prompt) }],
      options: {
        temperature: 0.1,
      }
    });

    return parseRouterOutput(response.message.content);
  } catch (error) {
    // If routing via local model fails, default to cloud to be safe
    console.error('Failed to run local intent router. Defaulting to CLOUD.');
    return 'CLOUD';
  }
}
