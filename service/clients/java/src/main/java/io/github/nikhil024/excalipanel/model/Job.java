// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that takes a while. */
public final class Job extends Thing {
    public Long begun() {
        return read("begun", Long.class);
    }

    public Job begun(Long value) {
        put("begun", value);
        return this;
    }

    /** What an import did. */
    public ImportCounts counts() {
        return read("counts", ImportCounts.class);
    }

    public Job counts(ImportCounts value) {
        put("counts", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Job created(Long value) {
        put("created", value);
        return this;
    }

    public Long ended() {
        return read("ended", Long.class);
    }

    public Job ended(Long value) {
        put("ended", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Job id(String value) {
        put("id", value);
        return this;
    }

    public JobKind kind() {
        return read("kind", JobKind.class);
    }

    public Job kind(JobKind value) {
        put("kind", value);
        return this;
    }

    public String landscape() {
        return read("landscape", String.class);
    }

    public Job landscape(String value) {
        put("landscape", value);
        return this;
    }

    public JobProblem problem() {
        return read("problem", JobProblem.class);
    }

    public Job problem(JobProblem value) {
        put("problem", value);
        return this;
    }

    /** From 0 to 100. */
    public Long progress() {
        return read("progress", Long.class);
    }

    public Job progress(Long value) {
        put("progress", value);
        return this;
    }

    public JobResult result() {
        return read("result", JobResult.class);
    }

    public Job result(JobResult value) {
        put("result", value);
        return this;
    }

    /** The revision of the landscape that an import made, or that something else is of. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public Job revision(Long value) {
        put("revision", value);
        return this;
    }

    public JobState state() {
        return read("state", JobState.class);
    }

    public Job state(JobState value) {
        put("state", value);
        return this;
    }
}
