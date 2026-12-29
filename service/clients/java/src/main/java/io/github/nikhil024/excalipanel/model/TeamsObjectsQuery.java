// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What teams.objects can be asked with. */
public final class TeamsObjectsQuery extends Thing {
    public String landscape() {
        return read("landscape", String.class);
    }

    public TeamsObjectsQuery landscape(String value) {
        put("landscape", value);
        return this;
    }

    /** Whether only its teams change it. */
    public Boolean locked() {
        return read("locked", Boolean.class);
    }

    public TeamsObjectsQuery locked(Boolean value) {
        put("locked", value);
        return this;
    }

    public ObjectKind type() {
        return read("type", ObjectKind.class);
    }

    public TeamsObjectsQuery type(ObjectKind value) {
        put("type", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public TeamsObjectsQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public TeamsObjectsQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
