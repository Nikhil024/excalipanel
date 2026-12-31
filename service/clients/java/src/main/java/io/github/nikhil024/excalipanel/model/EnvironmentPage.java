// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A part of a list. With `next` as `cursor` there's more of it. */
public final class EnvironmentPage extends Thing {
    public List<Environment> items() {
        return readList("items", Environment.class);
    }

    public EnvironmentPage items(List<Environment> value) {
        put("items", value);
        return this;
    }

    /** Missing at the end. */
    public String next() {
        return read("next", String.class);
    }

    public EnvironmentPage next(String value) {
        put("next", value);
        return this;
    }
}
