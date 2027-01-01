// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What work.list can be asked with. */
public final class WorkListQuery extends Thing {
    /** Those on this object or something in it, by its id. */
    public String object() {
        return read("object", String.class);
    }

    public WorkListQuery object(String value) {
        put("object", value);
        return this;
    }

    public WorkState state() {
        return read("state", WorkState.class);
    }

    public WorkListQuery state(WorkState value) {
        put("state", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public WorkListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public WorkListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
