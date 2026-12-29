// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What jobs.list can be asked with. */
public final class JobsListQuery extends Thing {
    public JobKind kind() {
        return read("kind", JobKind.class);
    }

    public JobsListQuery kind(JobKind value) {
        put("kind", value);
        return this;
    }

    public JobState state() {
        return read("state", JobState.class);
    }

    public JobsListQuery state(JobState value) {
        put("state", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public JobsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public JobsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
