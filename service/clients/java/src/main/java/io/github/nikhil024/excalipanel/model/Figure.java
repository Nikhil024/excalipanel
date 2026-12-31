// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** One of the four. Either there's a value, or why there's none. */
public final class Figure extends Thing {
    public Missing missing() {
        return read("missing", Missing.class);
    }

    public Figure missing(Missing value) {
        put("missing", value);
        return this;
    }

    /** How many releases it was worked out from. */
    public Long of() {
        return read("of", Long.class);
    }

    public Figure of(Long value) {
        put("of", value);
        return this;
    }

    public Double value() {
        return read("value", Double.class);
    }

    public Figure value(Double value) {
        put("value", value);
        return this;
    }
}
