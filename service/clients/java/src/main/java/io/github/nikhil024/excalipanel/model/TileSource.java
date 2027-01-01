// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What a tile tells about. */
public final class TileSource extends Thing {
    /** Only what's in this domain. */
    public String domain() {
        return read("domain", String.class);
    }

    public TileSource domain(String value) {
        put("domain", value);
        return this;
    }

    /** For what's about one. Without it the one that people use. */
    public String environment() {
        return read("environment", String.class);
    }

    public TileSource environment(String value) {
        put("environment", value);
        return this;
    }

    public String kind() {
        return read("kind", String.class);
    }

    public TileSource kind(String value) {
        put("kind", value);
        return this;
    }

    public TileMeasure measure() {
        return read("measure", TileMeasure.class);
    }

    public TileSource measure(TileMeasure value) {
        put("measure", value);
        return this;
    }

    /** For the numbers about releases: 4, 13, 26 or 52. */
    public Long weeks() {
        return read("weeks", Long.class);
    }

    public TileSource weeks(Long value) {
        put("weeks", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public TileSource text(String value) {
        put("text", value);
        return this;
    }

    public String address() {
        return read("address", String.class);
    }

    public TileSource address(String value) {
        put("address", value);
        return this;
    }

    /** How far back a line goes, in hours. */
    public Long hours() {
        return read("hours", Long.class);
    }

    public TileSource hours(Long value) {
        put("hours", value);
        return this;
    }

    public String query() {
        return read("query", String.class);
    }

    public TileSource query(String value) {
        put("query", value);
        return this;
    }

    /** Where in the answer it is, such as `data.items[0].count`. */
    public String path() {
        return read("path", String.class);
    }

    public TileSource path(String value) {
        put("path", value);
        return this;
    }
}
