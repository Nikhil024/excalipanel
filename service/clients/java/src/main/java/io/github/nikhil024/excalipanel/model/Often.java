// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** How often something of one kind was done. */
public final class Often extends Thing {
    public Long count() {
        return read("count", Long.class);
    }

    public Often count(Long value) {
        put("count", value);
        return this;
    }

    public Done deed() {
        return read("deed", Done.class);
    }

    public Often deed(Done value) {
        put("deed", value);
        return this;
    }
}
