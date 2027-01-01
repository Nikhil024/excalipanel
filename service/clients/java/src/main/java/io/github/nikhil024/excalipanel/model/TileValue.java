// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What one tile of a dashboard shows now. */
public final class TileValue extends Thing {
    public Double number() {
        return read("number", Double.class);
    }

    public TileValue number(Double value) {
        put("number", value);
        return this;
    }

    public String tile() {
        return read("tile", String.class);
    }

    public TileValue tile(String value) {
        put("tile", value);
        return this;
    }

    /** Whether it's fine, worth a look or bad, by the limits of the tile. */
    public TileTone tone() {
        return read("tone", TileTone.class);
    }

    public TileValue tone(TileTone value) {
        put("tone", value);
        return this;
    }

    /** All of it: also the lines of a list, what it's of how many, and why there's no number. */
    public JsonNode value() {
        return node("value");
    }

    public TileValue value(JsonNode value) {
        put("value", value);
        return this;
    }
}
