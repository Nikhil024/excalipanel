// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** How many records of a kind were touched. One that was touched by two changes counts twice. */
public final class Counted extends Thing {
    public Long changed() {
        return read("changed", Long.class);
    }

    public Counted changed(Long value) {
        put("changed", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Counted created(Long value) {
        put("created", value);
        return this;
    }

    public Long deleted() {
        return read("deleted", Long.class);
    }

    public Counted deleted(Long value) {
        put("deleted", value);
        return this;
    }

    public String kind() {
        return read("kind", String.class);
    }

    public Counted kind(String value) {
        put("kind", value);
        return this;
    }
}
