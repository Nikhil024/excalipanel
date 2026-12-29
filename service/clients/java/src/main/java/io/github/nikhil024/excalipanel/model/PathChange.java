// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class PathChange extends Thing {
    public String name() {
        return read("name", String.class);
    }

    public PathChange name(String value) {
        put("name", value);
        return this;
    }

    /** Its place among the paths of the step, from 0. */
    public Long position() {
        return read("position", Long.class);
    }

    public PathChange position(Long value) {
        put("position", value);
        return this;
    }
}
