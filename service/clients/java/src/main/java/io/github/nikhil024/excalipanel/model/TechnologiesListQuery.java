// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What technologies.list can be asked with. */
public final class TechnologiesListQuery extends Thing {
    /** Words in its name or description. */
    public String text() {
        return read("text", String.class);
    }

    public TechnologiesListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public TechnologiesListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public TechnologiesListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
