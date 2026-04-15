import OpenAI from 'openai';
import Anthropic from '@anthropic-ai/sdk';
import { GoogleGenerativeAI } from '@google/generative-ai';

export async function runCloudModel(prompt: string, model: string = 'gpt-4o'): Promise<string> {
  const modelName = model.toLowerCase();

  // Route depending on model name
  if (modelName.includes('claude')) {
    return runAnthropic(prompt, model);
  } else if (modelName.includes('gemini')) {
    return runGemini(prompt, model);
  } else if (modelName.includes('glm')) {
    return runGLM(prompt, model);
  } else {
    // Default to OpenAI
    return runOpenAI(prompt, model);
  }
}

async function runOpenAI(prompt: string, model: string): Promise<string> {
  const apiKey = process.env.OPENAI_API_KEY;
  if (!apiKey) throw new Error('OPENAI_API_KEY environment variable is not set.');

  const openai = new OpenAI({ apiKey });
  const completion = await openai.chat.completions.create({
    model,
    messages: [{ role: 'user', content: prompt }],
  });

  return completion.choices[0]?.message.content || '';
}

async function runAnthropic(prompt: string, model: string): Promise<string> {
  const apiKey = process.env.ANTHROPIC_API_KEY;
  if (!apiKey) throw new Error('ANTHROPIC_API_KEY environment variable is not set.');

  const anthropic = new Anthropic({ apiKey });
  const response = await anthropic.messages.create({
    model,
    max_tokens: 4096,
    messages: [{ role: 'user', content: prompt }],
  });

  // Antropic returns content array
  return response.content
     // @ts-ignore
    .map(block => block.text)
    .join('') || '';
}

async function runGemini(prompt: string, model: string): Promise<string> {
  const apiKey = process.env.GEMINI_API_KEY;
  if (!apiKey) throw new Error('GEMINI_API_KEY environment variable is not set.');

  const genAI = new GoogleGenerativeAI(apiKey);
  const genModel = genAI.getGenerativeModel({ model });

  const result = await genModel.generateContent(prompt);
  const response = result.response;
  return response.text();
}

async function runGLM(prompt: string, model: string): Promise<string> {
  const apiKey = process.env.ZHIPU_API_KEY;
  if (!apiKey) throw new Error('ZHIPU_API_KEY environment variable is not set.');

  const openai = new OpenAI({ 
    apiKey,
    baseURL: 'https://open.bigmodel.cn/api/paas/v4/'
  });
  
  const completion = await openai.chat.completions.create({
    model, // e.g. glm-4
    messages: [{ role: 'user', content: prompt }],
  });

  return completion.choices[0]?.message.content || '';
}
