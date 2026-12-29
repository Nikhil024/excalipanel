// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An object on a diagram. A new one needs `object`, and is put where there's room if it has neither `x` nor `y`. */
public final class PlacementFields extends Thing {
    public String frameId() {
        return read("frameId", String.class);
    }

    public PlacementFields frameId(String value) {
        put("frameId", value);
        return this;
    }

    public List<String> groupIds() {
        return readList("groupIds", String.class);
    }

    public PlacementFields groupIds(List<String> value) {
        put("groupIds", value);
        return this;
    }

    public Double height() {
        return read("height", Double.class);
    }

    public PlacementFields height(Double value) {
        put("height", value);
        return this;
    }

    /** How an opened object shows what's in it. */
    public Inside inside() {
        return read("inside", Inside.class);
    }

    public PlacementFields inside(Inside value) {
        put("inside", value);
        return this;
    }

    /** Whether it can't be moved in the app until somebody unlocks it. */
    public Boolean locked() {
        return read("locked", Boolean.class);
    }

    public PlacementFields locked(Boolean value) {
        put("locked", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public PlacementFields object(String value) {
        put("object", value);
        return this;
    }

    public StyleFields style() {
        return read("style", StyleFields.class);
    }

    public PlacementFields style(StyleFields value) {
        put("style", value);
        return this;
    }

    public Double width() {
        return read("width", Double.class);
    }

    public PlacementFields width(Double value) {
        put("width", value);
        return this;
    }

    public Double x() {
        return read("x", Double.class);
    }

    public PlacementFields x(Double value) {
        put("x", value);
        return this;
    }

    public Double y() {
        return read("y", Double.class);
    }

    public PlacementFields y(Double value) {
        put("y", value);
        return this;
    }

    /** Higher ones are in front. */
    public Double z() {
        return read("z", Double.class);
    }

    public PlacementFields z(Double value) {
        put("z", value);
        return this;
    }
}
