// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Tile extends Thing {
    public Double bad() {
        return read("bad", Double.class);
    }

    public Tile bad(Double value) {
        put("bad", value);
        return this;
    }

    public Long h() {
        return read("h", Long.class);
    }

    public Tile h(Long value) {
        put("h", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Tile id(String value) {
        put("id", value);
        return this;
    }

    /** For a status: from where on it's worth a look, and from where on it's bad. If the second is lower, less is worse. */
    public Double look() {
        return read("look", Double.class);
    }

    public Tile look(Double value) {
        put("look", value);
        return this;
    }

    public TileShow show() {
        return read("show", TileShow.class);
    }

    public Tile show(TileShow value) {
        put("show", value);
        return this;
    }

    public AnyTileSource source() {
        return read("source", AnyTileSource.class);
    }

    public Tile source(AnyTileSource value) {
        put("source", value);
        return this;
    }

    /** What it's called. Without one it's what it tells about. */
    public String title() {
        return read("title", String.class);
    }

    public Tile title(String value) {
        put("title", value);
        return this;
    }

    /** What's behind a number of another program, such as `ms`. */
    public String unit() {
        return read("unit", String.class);
    }

    public Tile unit(String value) {
        put("unit", value);
        return this;
    }

    public Long w() {
        return read("w", Long.class);
    }

    public Tile w(Long value) {
        put("w", value);
        return this;
    }

    /** Where it is, in columns and rows from the top left, and how large. */
    public Long x() {
        return read("x", Long.class);
    }

    public Tile x(Long value) {
        put("x", value);
        return this;
    }

    public Long y() {
        return read("y", Long.class);
    }

    public Tile y(Long value) {
        put("y", value);
        return this;
    }
}
