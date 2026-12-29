// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A proposal. What's in it is read and changed with `?draft=` at the other operations. */
public final class DraftInfo extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public DraftInfo author(String value) {
        put("author", value);
        return this;
    }

    /** While it's open: how many conflicts there are with what was changed since. */
    public Long conflicts() {
        return read("conflicts", Long.class);
    }

    public DraftInfo conflicts(Long value) {
        put("conflicts", value);
        return this;
    }

    /** Everybody who changed it. */
    public List<String> contributors() {
        return readList("contributors", String.class);
    }

    public DraftInfo contributors(List<String> value) {
        put("contributors", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public DraftInfo created(Long value) {
        put("created", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public DraftInfo description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public DraftInfo id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public DraftInfo name(String value) {
        put("name", value);
        return this;
    }

    /** While it's open: what to send back for merging it, once you've looked at what it changes. */
    public Reviewed reviewed() {
        return read("reviewed", Reviewed.class);
    }

    public DraftInfo reviewed(Reviewed value) {
        put("reviewed", value);
        return this;
    }

    public DraftStatus status() {
        return read("status", DraftStatus.class);
    }

    public DraftInfo status(DraftStatus value) {
        put("status", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public DraftInfo updated(Long value) {
        put("updated", value);
        return this;
    }
}
