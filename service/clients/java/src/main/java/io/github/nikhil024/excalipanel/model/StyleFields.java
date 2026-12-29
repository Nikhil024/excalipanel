// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class StyleFields extends Thing {
    public String background() {
        return read("background", String.class);
    }

    public StyleFields background(String value) {
        put("background", value);
        return this;
    }

    public String fillStyle() {
        return read("fillStyle", String.class);
    }

    public StyleFields fillStyle(String value) {
        put("fillStyle", value);
        return this;
    }

    public Double opacity() {
        return read("opacity", Double.class);
    }

    public StyleFields opacity(Double value) {
        put("opacity", value);
        return this;
    }

    public Double roughness() {
        return read("roughness", Double.class);
    }

    public StyleFields roughness(Double value) {
        put("roughness", value);
        return this;
    }

    public String stroke() {
        return read("stroke", String.class);
    }

    public StyleFields stroke(String value) {
        put("stroke", value);
        return this;
    }

    public String strokeStyle() {
        return read("strokeStyle", String.class);
    }

    public StyleFields strokeStyle(String value) {
        put("strokeStyle", value);
        return this;
    }

    public Double strokeWidth() {
        return read("strokeWidth", Double.class);
    }

    public StyleFields strokeWidth(Double value) {
        put("strokeWidth", value);
        return this;
    }
}
