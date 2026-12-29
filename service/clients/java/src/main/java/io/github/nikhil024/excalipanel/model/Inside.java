// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An object that's a frame around what's in it, or was one. */
public final class Inside extends Thing {
    /** The same for connections with an end in there. */
    public Map<String, EdgeView> edges() {
        return readMap("edges", EdgeView.class);
    }

    public Inside edges(Map<String, EdgeView> value) {
        put("edges", value);
        return this;
    }

    public Double height() {
        return read("height", Double.class);
    }

    public Inside height(Double value) {
        put("height", value);
        return this;
    }

    /** Whether it's a frame now. */
    public Boolean open() {
        return read("open", Boolean.class);
    }

    public Inside open(Boolean value) {
        put("open", value);
        return this;
    }

    /** While it's closed, what was in it, to have it in the same places again. Nothing goes by these before that. */
    public Map<String, Placement> placements() {
        return readMap("placements", Placement.class);
    }

    public Inside placements(Map<String, Placement> value) {
        put("placements", value);
        return this;
    }

    /** The size it has when it isn't one. */
    public Double width() {
        return read("width", Double.class);
    }

    public Inside width(Double value) {
        put("width", value);
        return this;
    }
}
