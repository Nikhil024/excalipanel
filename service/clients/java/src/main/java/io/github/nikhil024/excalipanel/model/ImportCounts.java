// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** How many records of a file are new, change something, or are there already. */
public final class ImportCounts extends Thing {
    public Long changed() {
        return read("changed", Long.class);
    }

    public ImportCounts changed(Long value) {
        put("changed", value);
        return this;
    }

    /** Those that are in none of the files any more, and are taken out. Only for what's written by hand. */
    public Long gone() {
        return read("gone", Long.class);
    }

    public ImportCounts gone(Long value) {
        put("gone", value);
        return this;
    }

    public Long new_() {
        return read("new", Long.class);
    }

    public ImportCounts new_(Long value) {
        put("new", value);
        return this;
    }

    public Long same() {
        return read("same", Long.class);
    }

    public ImportCounts same(Long value) {
        put("same", value);
        return this;
    }
}
