package io.github.nikhil024.excalipanel;

import io.github.nikhil024.excalipanel.model.Job;

/** A job that didn't work out. {@code job.problem()} says why, and what in a file is wrong. */
public final class JobException extends RuntimeException {
    private static final long serialVersionUID = 1;

    public final transient Job job;

    JobException(Job job) {
        super(job.problem() == null ? "The job is " + job.state() : job.problem().message());
        this.job = job;
    }
}
