import { caller, type Settings } from './client.js';
import { Groups } from './generated.js';

export * from './client.js';
export * from './generated.js';

/** The shared landscapes of a server of Excalipanel. */
export class Excalipanel extends Groups {
  constructor(settings: Settings) {
    super(caller(settings));
  }
}
