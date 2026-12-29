// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Camera extends Thing {
    /** The scene point at the top left. */
    public List<Double> scroll() {
        return readList("scroll", Double.class);
    }

    public Camera scroll(List<Double> value) {
        put("scroll", value);
        return this;
    }

    public Double zoom() {
        return read("zoom", Double.class);
    }

    public Camera zoom(Double value) {
        put("zoom", value);
        return this;
    }
}
