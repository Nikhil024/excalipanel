// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A proposal with all that it changes. */
public final class DraftDetail extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public DraftDetail author(String value) {
        put("author", value);
        return this;
    }

    /** What it changes of how things were when it was started. */
    public List<DraftChange> changes() {
        return readList("changes", DraftChange.class);
    }

    public DraftDetail changes(List<DraftChange> value) {
        put("changes", value);
        return this;
    }

    /** While it's open: how many conflicts there are with what was changed since. */
    public Long conflicts() {
        return read("conflicts", Long.class);
    }

    public DraftDetail conflicts(Long value) {
        put("conflicts", value);
        return this;
    }

    /** Everybody who changed it. */
    public List<String> contributors() {
        return readList("contributors", String.class);
    }

    public DraftDetail contributors(List<String> value) {
        put("contributors", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public DraftDetail created(Long value) {
        put("created", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public DraftDetail description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public DraftDetail id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public DraftDetail name(String value) {
        put("name", value);
        return this;
    }

    /** While it's open: what to send back for merging it, once you've looked at what it changes. */
    public Reviewed reviewed() {
        return read("reviewed", Reviewed.class);
    }

    public DraftDetail reviewed(Reviewed value) {
        put("reviewed", value);
        return this;
    }

    public DraftStatus status() {
        return read("status", DraftStatus.class);
    }

    public DraftDetail status(DraftStatus value) {
        put("status", value);
        return this;
    }

    /** What has to be decided. Empty if it can be merged as it is. */
    public List<DraftConflict> toDecide() {
        return readList("toDecide", DraftConflict.class);
    }

    public DraftDetail toDecide(List<DraftConflict> value) {
        put("toDecide", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public DraftDetail updated(Long value) {
        put("updated", value);
        return this;
    }
}
