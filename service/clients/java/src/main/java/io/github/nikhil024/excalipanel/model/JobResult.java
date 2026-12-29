// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What can be fetched. */
public final class JobResult extends Thing {
    public String mime() {
        return read("mime", String.class);
    }

    public JobResult mime(String value) {
        put("mime", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public JobResult name(String value) {
        put("name", value);
        return this;
    }

    /** In bytes. */
    public Long size() {
        return read("size", Long.class);
    }

    public JobResult size(Long value) {
        put("size", value);
        return this;
    }

    /** When it's deleted. */
    public Long until() {
        return read("until", Long.class);
    }

    public JobResult until(Long value) {
        put("until", value);
        return this;
    }
}
