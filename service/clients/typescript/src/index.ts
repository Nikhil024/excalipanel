import { caller, type Connect, type Looking } from './client.js';
import { Groups, type Job } from './generated.js';

export * from './client.js';
export * from './generated.js';

/** The shared landscapes of a server of Excalipanel. */
export class Excalipanel extends Groups {
  constructor(settings: Connect) {
    super(caller(settings));
  }
}

/** A job that didn't work out. `job.problem` says why, and what in a file is wrong. */
export class JobError extends Error {
  override name = 'JobError';
  constructor(readonly job: Job) {
    super(job.problem?.message ?? `The job is ${job.state}`);
  }
}

/** Waits for an import or an export, and gives the job once it's done. Fails with `JobError` if it didn't work out. */
export async function finished(api: Excalipanel, landscape: string, job: Job, options: Looking & { patience?: number } = {}): Promise<Job> {
  const until = Date.now() + (options.patience ?? 10 * 60_000);
  let now = job;
  for (let wait = 200; now.state === 'waiting' || now.state === 'running'; wait = Math.min(wait * 1.5, 5000)) {
    if (Date.now() > until) throw new Error(`The job ${job.id} takes too long. It goes on by itself`);
    await new Promise(r => setTimeout(r, wait));
    now = await api.jobs.get({ landscape, job: job.id }, options);
  }
  if (now.state !== 'done') throw new JobError(now);
  return now;
}
