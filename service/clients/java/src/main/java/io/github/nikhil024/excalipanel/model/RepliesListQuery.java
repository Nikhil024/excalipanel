// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What replies.list can be asked with. */
public final class RepliesListQuery extends Thing {
    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public RepliesListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public RepliesListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
