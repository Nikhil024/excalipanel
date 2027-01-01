// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A page with tiles. */
public final class Dashboard extends Thing {
    public Long created() {
        return read("created", Long.class);
    }

    public Dashboard created(Long value) {
        put("created", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Dashboard id(String value) {
        put("id", value);
        return this;
    }

    /** Whether links to the whole landscape and to parts of it have it too. */
    public Boolean inLinks() {
        return read("inLinks", Boolean.class);
    }

    public Dashboard inLinks(Boolean value) {
        put("inLinks", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Dashboard name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public Dashboard order(Double value) {
        put("order", value);
        return this;
    }

    public List<Tile> tiles() {
        return readList("tiles", Tile.class);
    }

    public Dashboard tiles(List<Tile> value) {
        put("tiles", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Dashboard updated(Long value) {
        put("updated", value);
        return this;
    }
}
