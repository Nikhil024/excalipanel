// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** All that's on a diagram, each by its id. */
public final class Content extends Thing {
    /** The color behind all of it, white if there's none. */
    public String background() {
        return read("background", String.class);
    }

    public Content background(String value) {
        put("background", value);
        return this;
    }

    /** What's drawn by hand over the objects, from the back to the front. The elements are those of Excalidraw. */
    public List<JsonNode> drawing() {
        return readList("drawing", JsonNode.class);
    }

    public Content drawing(List<JsonNode> value) {
        put("drawing", value);
        return this;
    }

    /** The connections that are drawn. */
    public Map<String, EdgeView> edges() {
        return readMap("edges", EdgeView.class);
    }

    public Content edges(Map<String, EdgeView> value) {
        put("edges", value);
        return this;
    }

    /** The objects on it, and where they are. */
    public Map<String, Placement> placements() {
        return readMap("placements", Placement.class);
    }

    public Content placements(Map<String, Placement> value) {
        put("placements", value);
        return this;
    }

    /** The same behind the objects. */
    public List<JsonNode> under() {
        return readList("under", JsonNode.class);
    }

    public Content under(List<JsonNode> value) {
        put("under", value);
        return this;
    }
}
