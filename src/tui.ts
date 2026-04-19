import { createInterface } from 'node:readline/promises';
import { stdin as input, stdout as output } from 'node:process';
import chalk from 'chalk';
import { executeHybridRequest, type HybridRequestOptions } from './app.js';
import type { IntendedTarget } from './router.js';

type ChatMessage = {
  role: 'assistant' | 'error' | 'system' | 'user';
  content: string;
  meta?: string;
};

type ChatState = {
  messages: ChatMessage[];
  status: string;
  cloudModel: string;
  localModel: string;
};

const BORDER = {
  bottomLeft: '└',
  bottomRight: '┘',
  horizontal: '─',
  topLeft: '┌',
  topRight: '┐',
  vertical: '│',
};

const SPINNER_FRAMES = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

export function wrapText(text: string, width: number): string[] {
  if (width <= 0) {
    return [text];
  }

  const lines: string[] = [];

  for (const rawLine of text.split('\n')) {
    const words = rawLine.split(/\s+/).filter(Boolean);

    if (words.length === 0) {
      lines.push('');
      continue;
    }

    let current = '';
    for (const word of words) {
      if (!current) {
        current = word;
        continue;
      }

      if (`${current} ${word}`.length <= width) {
        current = `${current} ${word}`;
        continue;
      }

      lines.push(current);
      current = word;
    }

    if (current) {
      lines.push(current);
    }
  }

  return lines.length > 0 ? lines : [''];
}

function truncateLine(text: string, width: number): string {
  if (width <= 0) {
    return '';
  }

  if (text.length <= width) {
    return text;
  }

  if (width === 1) {
    return '…';
  }

  return `${text.slice(0, width - 1)}…`;
}

function paintLine(text: string, width: number): string {
  const visible = truncateLine(text, width);
  return `${visible}${' '.repeat(Math.max(0, width - visible.length))}`;
}

function cardLines(title: string, body: string, width: number, tone: (value: string) => string): string[] {
  const innerWidth = Math.max(12, width - 4);
  const bodyLines = wrapText(body, innerWidth);
  const top = tone(`${BORDER.topLeft}${BORDER.horizontal.repeat(width - 2)}${BORDER.topRight}`);
  const bottom = tone(`${BORDER.bottomLeft}${BORDER.horizontal.repeat(width - 2)}${BORDER.bottomRight}`);
  const titleLine = tone(BORDER.vertical) + ` ${chalk.bold(truncateLine(title, innerWidth))}${' '.repeat(Math.max(0, innerWidth - title.length))} ` + tone(BORDER.vertical);

  const content = bodyLines.map((line) => `${tone(BORDER.vertical)} ${paintLine(line, innerWidth)} ${tone(BORDER.vertical)}`);

  return [top, titleLine, ...content, bottom];
}

function getMessageTone(role: ChatMessage['role']): (value: string) => string {
  switch (role) {
    case 'assistant':
      return chalk.hex('#f08c00');
    case 'error':
      return chalk.hex('#d9480f');
    case 'system':
      return chalk.hex('#0b7285');
    case 'user':
      return chalk.hex('#2b8a3e');
  }
}

function getMessageTitle(message: ChatMessage): string {
  switch (message.role) {
    case 'assistant':
      return message.meta ? `AI ${message.meta}` : 'AI';
    case 'error':
      return 'Error';
    case 'system':
      return 'System';
    case 'user':
      return 'You';
  }
}

function renderViewport(state: ChatState): string {
  const width = Math.max(80, output.columns || 100);
  const height = Math.max(26, output.rows || 30);
  const contentWidth = Math.min(width - 4, 96);

  const header = [
    chalk.bgHex('#103c5a').hex('#f8f0e3').bold(` HYAI Command Deck `),
    chalk.hex('#5c7cfa')('hybrid routing'),
    chalk.hex('#495057')(`local ${state.localModel}`),
    chalk.hex('#495057')(`cloud ${state.cloudModel}`),
  ].join(chalk.hex('#adb5bd')(' • '));

  const heroLines = [
    header,
    chalk.hex('#495057')('A terminal cockpit for local-first chats with cloud escalation when the prompt needs more reasoning.'),
    `${chalk.hex('#0b7285')('Status')} ${chalk.bold(state.status)}`,
    chalk.hex('#868e96')('Tips: type /quit to exit, /clear to reset the conversation viewport.'),
    '',
  ];

  const renderedMessages = state.messages.flatMap((message) => {
    const card = cardLines(
      getMessageTitle(message),
      message.content,
      contentWidth,
      getMessageTone(message.role),
    );

    return [...card, ''];
  });

  const footer = [
    chalk.hex('#868e96')(BORDER.horizontal.repeat(contentWidth)),
    chalk.hex('#495057')('Input dock ready. Press enter to send your next prompt.'),
  ];

  const lines = [...heroLines, ...renderedMessages, ...footer];
  const visible = lines.slice(Math.max(0, lines.length - (height - 2)));

  return `\x1b[2J\x1b[H${visible.join('\n')}`;
}

function enterAltScreen(): void {
  if (!output.isTTY) {
    return;
  }

  output.write('\x1b[?1049h\x1b[?25h');
}

function leaveAltScreen(): void {
  if (!output.isTTY) {
    return;
  }

  output.write('\x1b[?1049l\x1b[?25h');
}

export async function startChatTui(options: HybridRequestOptions): Promise<void> {
  const state: ChatState = {
    cloudModel: options.cloudModel,
    localModel: options.localModel,
    messages: [
      {
        role: 'system',
        content: 'Welcome aboard. Ask anything and I will route simple prompts locally and escalate heavier requests to the configured cloud model.',
      },
    ],
    status: 'Idle',
  };

  const rl = createInterface({ input, output });

  const restore = () => {
    rl.close();
    leaveAltScreen();
  };

  const handleSignal = () => {
    restore();
    process.exit(0);
  };

  process.once('SIGINT', handleSignal);
  process.once('SIGTERM', handleSignal);

  enterAltScreen();

  try {
    while (true) {
      output.write(renderViewport(state));
      const userPrompt = await rl.question(chalk.hex('#103c5a').bold('\nPrompt › '));
      const trimmed = userPrompt.trim();

      if (!trimmed) {
        state.status = 'Waiting for input';
        continue;
      }

      if (trimmed === '/quit' || trimmed === 'exit' || trimmed === 'quit') {
        state.status = 'Session closed';
        break;
      }

      if (trimmed === '/clear') {
        state.messages = state.messages.filter((message) => message.role === 'system').slice(-1);
        state.status = 'Viewport cleared';
        continue;
      }

      state.messages.push({ role: 'user', content: trimmed });

      const startedAt = Date.now();
      let frame = 0;
      state.status = `${SPINNER_FRAMES[frame]} Routing and generating`;
      output.write(renderViewport(state));

      const spinner = setInterval(() => {
        frame = (frame + 1) % SPINNER_FRAMES.length;
        state.status = `${SPINNER_FRAMES[frame]} Routing and generating`;
        output.write(renderViewport(state));
      }, 90);

      try {
        const result = await executeHybridRequest(trimmed, options);
        const durationMs = Date.now() - startedAt;
        state.messages.push({
          role: 'assistant',
          content: result.response,
          meta: `${result.intent} • ${durationMs}ms`,
        });
        state.status = buildStatusLabel(result.intent, durationMs);
      } catch (error) {
        const message = error instanceof Error ? error.message : 'Unknown error';
        state.messages.push({ role: 'error', content: message });
        state.status = 'Request failed';
      } finally {
        clearInterval(spinner);
      }
    }
  } finally {
    process.removeListener('SIGINT', handleSignal);
    process.removeListener('SIGTERM', handleSignal);
    restore();
  }
}

function buildStatusLabel(intent: IntendedTarget, durationMs: number): string {
  const route = intent === 'LOCAL'
    ? chalk.hex('#2b8a3e')('Local route')
    : chalk.hex('#1c7ed6')('Cloud route');

  return `${route} completed in ${durationMs}ms`;
}
