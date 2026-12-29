// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What looks different on one diagram. The values are those of an element. */
public final class Style extends Thing {
    public String background() {
        return read("background", String.class);
    }

    public Style background(String value) {
        put("background", value);
        return this;
    }

    public String fillStyle() {
        return read("fillStyle", String.class);
    }

    public Style fillStyle(String value) {
        put("fillStyle", value);
        return this;
    }

    public Double opacity() {
        return read("opacity", Double.class);
    }

    public Style opacity(Double value) {
        put("opacity", value);
        return this;
    }

    public Double roughness() {
        return read("roughness", Double.class);
    }

    public Style roughness(Double value) {
        put("roughness", value);
        return this;
    }

    public String stroke() {
        return read("stroke", String.class);
    }

    public Style stroke(String value) {
        put("stroke", value);
        return this;
    }

    public String strokeStyle() {
        return read("strokeStyle", String.class);
    }

    public Style strokeStyle(String value) {
        put("strokeStyle", value);
        return this;
    }

    public Double strokeWidth() {
        return read("strokeWidth", Double.class);
    }

    public Style strokeWidth(Double value) {
        put("strokeWidth", value);
        return this;
    }
}
