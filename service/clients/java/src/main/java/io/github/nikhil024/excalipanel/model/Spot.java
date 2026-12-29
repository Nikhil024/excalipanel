// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Where a step goes: only one of these. Without any it's the end of the flow. */
public final class Spot extends Thing {
    /** After this step, on the same path as it. */
    public String after() {
        return read("after", String.class);
    }

    public Spot after(String value) {
        put("after", value);
        return this;
    }

    /** Before this step, on the same path as it. */
    public String before() {
        return read("before", String.class);
    }

    public Spot before(String value) {
        put("before", value);
        return this;
    }

    /** At the end of this path. */
    public String path() {
        return read("path", String.class);
    }

    public Spot path(String value) {
        put("path", value);
        return this;
    }
}
