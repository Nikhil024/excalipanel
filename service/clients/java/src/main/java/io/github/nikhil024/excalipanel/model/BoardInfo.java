// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A board as it's listed, for somebody. */
public final class BoardInfo extends Thing {
    /** What whoever asks may do with it. */
    public Access access() {
        return read("access", Access.class);
    }

    public BoardInfo access(Access value) {
        put("access", value);
        return this;
    }

    public Long changed() {
        return read("changed", Long.class);
    }

    public BoardInfo changed(Long value) {
        put("changed", value);
        return this;
    }

    public String changedBy() {
        return read("changedBy", String.class);
    }

    public BoardInfo changedBy(String value) {
        put("changedBy", value);
        return this;
    }

    /** Whether it's only for those who were named. */
    public Boolean closed() {
        return read("closed", Boolean.class);
    }

    public BoardInfo closed(Boolean value) {
        put("closed", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public BoardInfo created(Long value) {
        put("created", value);
        return this;
    }

    public Long deleted() {
        return read("deleted", Long.class);
    }

    public BoardInfo deleted(Long value) {
        put("deleted", value);
        return this;
    }

    public String folder() {
        return read("folder", String.class);
    }

    public BoardInfo folder(String value) {
        put("folder", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public BoardInfo id(String value) {
        put("id", value);
        return this;
    }

    /** The landscape that it's in, if it isn't beside them. */
    public String landscape() {
        return read("landscape", String.class);
    }

    public BoardInfo landscape(String value) {
        put("landscape", value);
        return this;
    }

    public String madeBy() {
        return read("madeBy", String.class);
    }

    public BoardInfo madeBy(String value) {
        put("madeBy", value);
        return this;
    }

    /** Whether they decide whom it's for, and can delete it. */
    public Boolean manages() {
        return read("manages", Boolean.class);
    }

    public BoardInfo manages(Boolean value) {
        put("manages", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public BoardInfo name(String value) {
        put("name", value);
        return this;
    }

    public String organization() {
        return read("organization", String.class);
    }

    public BoardInfo organization(String value) {
        put("organization", value);
        return this;
    }

    /** That of its last change. */
    public Long revision() {
        return read("revision", Long.class);
    }

    public BoardInfo revision(Long value) {
        put("revision", value);
        return this;
    }
}
