// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What to change on a diagram. All that isn't said stays as it is. Null takes something off. */
public final class ContentFields extends Thing {
    public String background() {
        return read("background", String.class);
    }

    public ContentFields background(String value) {
        put("background", value);
        return this;
    }

    /** Elements of Excalidraw over the objects. Of one that's there it's enough to say the fields that change. */
    public Map<String, JsonNode> drawing() {
        return readMap("drawing", JsonNode.class);
    }

    public ContentFields drawing(Map<String, JsonNode> value) {
        put("drawing", value);
        return this;
    }

    public Map<String, EdgeFields> edges() {
        return readMap("edges", EdgeFields.class);
    }

    public ContentFields edges(Map<String, EdgeFields> value) {
        put("edges", value);
        return this;
    }

    /** Whether the connections of what's new on it are drawn. They are if nothing is said. */
    public Boolean lines() {
        return read("lines", Boolean.class);
    }

    public ContentFields lines(Boolean value) {
        put("lines", value);
        return this;
    }

    /** Objects to put where there's room, as the app does. Those that are on it already stay where they are. */
    public List<String> place() {
        return readList("place", String.class);
    }

    public ContentFields place(List<String> value) {
        put("place", value);
        return this;
    }

    /** By their ids. For something new that's one of your own. */
    public Map<String, PlacementFields> placements() {
        return readMap("placements", PlacementFields.class);
    }

    public ContentFields placements(Map<String, PlacementFields> value) {
        put("placements", value);
        return this;
    }

    /** The same behind the objects. One that was over them goes behind them. */
    public Map<String, JsonNode> under() {
        return readMap("under", JsonNode.class);
    }

    public ContentFields under(Map<String, JsonNode> value) {
        put("under", value);
        return this;
    }
}
